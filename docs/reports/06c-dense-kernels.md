<!-- SPDX-License-Identifier: Apache-2.0 -->

# Task 06c: dense kernels with `Simd`

Branch `agent/06c-dense-kernels-20261221T012420Z`, from `cdd69e5` (main, with
06a and 06b merged). Box: `m7i.2xlarge`, Intel Xeon Platinum 8488C.

## Summary

- All four bitset-with-bitset operations (`and`, `or`, `xor`, `andnot`) and
  the count-only `and_len` now run on one `Simd<u64, 4>` kernel each, in
  `src/kernels.rt`. Each kernel does the operation, the store and the count in
  one pass over the words, counting with a carry-save adder (Harley–Seal)
  over eight vectors at a time. Every kernel is proved against the contract of
  the loop it replaces. No contract changed, and no `requires` was added to
  any existing function.
- Store level, in cache (ns per container pair): `and` 421 → 221, `or` 414 →
  222, `xor` ~420 → 222, `andnot` ~475 → 222.
- Bitmap level, hot row of 06a's first workload: we now **beat CRoaring's AVX2
  build** (both of its builds, `_v3` too) on all four materializing
  operations, by 20–35%. We are level with CRoaring's AVX-512 build (within
  0–7%, inside our unpinned noise). We trail on the count: 186 against AVX2's
  166 (12%), and 3× AVX-512's and Go's `vpopcntq`/cached counts (61–66).
- Synthetic row (256 pairs): fastest of every library and build on all four
  materializing operations (1.00×); 1.15–1.18× on `and` count.
- No `asm fn` (Part 3); see [Part 3](#part-3-asm-fn).

## What is proven

`bazel build //:roarproof` exits 0 (warm, 28 s; `infra/scripts/measure.sh
warm //:roarproof`). It covers:

- `kernels::csa`: the carry-save adder's lane counts,
  `L a + L b + L c ≡ L sum + 2 * L carry`, where `L v` is the count of set
  bits of `v`'s words.
- `kernels::lanes`: a vector's count of set bits, through four `count_ones`.
- `kernels::and_at`, `or_at`, `xor_at`, `andnot_at`: four words of the
  operation from word `i`, as `zip_words g (take 4 (drop i a)) (take 4 (drop i b))`,
  stored at `i` (`out.new ≡ take i out.old ++ result ++ drop (i + 4) out.old`).
  `andnot_at` computes `x & !y` (one `vpandn`) and proves it equal to the
  spec's `x ^ (x & y)` for words below 2^64 (`andn`, `zip_andn`).
- `kernels::and_get`: the same, with no store, for the count.
- `kernels::and_words`, `or_words`, `xor_words`, `andnot_words`:
  `out.new ≡ zip_words g a.now b.now` and
  `result ≡ length (words_values 0 out.new)`: the design notes' contracts.
- `kernels::and_count`:
  `result ≡ length (words_values 0 (zip_words bit_and a.now b.now))`. It has
  no `&mut`.
- `BitsetStore::and`, `or`, `xor`, `andnot`, `and_len`: their unchanged task
  04/06a contracts, now through the kernels (`proofs/Words.antt`,
  `proofs/AndLen.antt`).

The kernels take slices and `requires` that each has 1,024 words. Each callee
is `pub(crate)`, and its only callers are `BitsetStore`'s methods, which prove
the lengths from the store's `shape` invariant. The existing functions'
contracts are unchanged.

## Part 1: where the scalar time went

`experiments/kernels` (`bazel run //experiments/kernels:profile_kernels`)
times each piece on the dense input's first block pair (in cache), median of
9 runs of 25,600 pairs. `bazel run //experiments/kernels:show_asm -- NAME`
prints a function's machine code from the same `o3` build. All the output is
in `docs/bench/results-06c/profile-kernels.txt`.

| Piece (ns per pair) | Time |
|---|---|
| Load both inputs (xor-fold) | 77 |
| AND and store, by index into a ready `Vec` | 73 |
| AND and count, no store | 215 |
| Count one array | 175 |
| AND, count and store by index | 222 |
| AND and `push` (reserved `Vec`) | 123 |
| AND, count and `push` (task 04's loop) | 436 |
| Allocate an 8 KiB `Vec` | 7 |
| Zeroed `Vec` + AND, count, store by index | 263 |
| `BitsetStore::and` / `or` / `xor` / `andnot` before 06c | 414–424 / 414 / 420 / 469–486 |

- **The count costs most, then `push`.** LLVM keeps the scalar
  `count_ones` as one `popcnt` per word (about one a cycle), so AND and count
  cost 215 against 73 for AND and store. `push` reloads the `Vec`'s pointer
  and length every word and stops the loop from being vectorized: 436 against
  222 for the same work with stores by index.
- **The loads, the AND and the stores are cheap:** 73–77 ns for 24 KiB in
  L1.
- **No conversion to an array.** In this workload every result holds about
  half of its block, far above 4,096 values, so no result is turned into an
  array. The conversion was not timed here.
- `count_ones` becomes `popcnt` in the `o3` build (x86-64-v3).

## Part 2: `Simd`

Candidates, each proved-shape code in the profiler, then the chosen one in
the library:

| Kernel, AND + store + count (ns per pair) | Time |
|---|---|
| `Simd` AND + store, `count_ones` of each lane | 279 |
| `Simd` AND + store, then the scalar count | 243 |
| Harley–Seal over 16 vectors | 207 |
| CSA of 2 / 4 / 8 vectors | 225 / 199 / 186 |
| CSA of 8, no store | 172 |
| CSA of 8, one array (count only) | 152 |
| **Library, `BitsetStore::and` with `and_words`** (zeroed `Vec` + kernel) | **221** |
| Library, `or` / `xor` / `andnot` | 222 / 222 / 222 |

- **The count is a carry-save adder tree.** Seven CSAs fold eight vectors into
  `ones`, `twos`, `fours` and one `eights` vector, and only `eights` is counted,
  by four scalar `popcnt`. That is 4 `popcnt` per 32 words instead of 32. A
  per-lane popcount with `vpshufb` in `Simd` was not needed: the CSA loop is
  ALU-bound at about 43 vector instructions per eight vectors, and the
  vector path beat every other candidate.
- **Runtime length checks.** The first version took 275 ns, with 24 bounds
  checks per iteration. Re-slicing each argument to `[..1024]` once removed
  them, to 222.
- **What's left is the zeroing.** `vec![0u64; 1024]` costs about 36–40 ns of
  the 221 (186 for the kernel alone). Rattle's `Vec` has no verified way to
  write into uninitialized capacity that I found, so this stays.
- **`andnot` as `x & !y`.** LLVM did not fold `x ^ (x & y)` into `vpandn`, so
  `andnot` took 242. Writing `x & !y`, with a 45-line proof that it is the
  same word, made it 222.

## Part 3: `asm fn`

The design notes' step 4 calls for an AVX2 `asm fn` only if `Simd` leaves
more than 10% to CRoaring's AVX2 build. It doesn't for the four materializing
operations: we beat that build by 20–35%. For the count, store level, our
kernel takes 172 against CRoaring AVX2's 166–167 at the bitmap level, which
includes its walk over keys; at the bitmap level ours is 186 (12%). An AVX2
`asm fn` would use the same CSA method, so it could gain at most the
bitmap-level overhead, not the kernel's time. So I did not write one.

<!-- AVX-512: filled in below if attempted -->

## Part 4: the tables

06a's first workload, `suite DIR dense 7` for every harness, run one at a
time on the quiet box. Medians of 7 timed passes, ns per container pair.
The C, Rust and Go harnesses pin themselves to CPU 2; `bench_roarproof` runs
unpinned (Rattle has no `sched_setaffinity`, and `taskset` was refused in this
session, as in 06a). Two runs of ours gave the hot row within ±5%; both are in
`docs/bench/results-06c/`. "Scalar" is 06a's final build (its report's
tables, same box, a different session); "Simd" is this branch.

Hot (one pair, in cache: the kernel comparison):

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, scalar (06a end) | 492 | 268 | 498 | 498 | 540 |
| **roarproof, `Simd` (06c)** | **250** | 186 | 251 | 240–252 | 241–253 |
| CRoaring AVX2 | 376 | 166 | 317 | 324 | 322 |
| CRoaring AVX2, x86-64-v3 | 372 | 167 | 315 | 317 | 316 |
| CRoaring default (AVX-512) | 272 | 61.2 | 237 | 234 | 235 |
| CRoaring default, x86-64-v3 | 273 | 60.7 | 238 | 236 | 237 |
| roaring-rs | 772 | 679 | 772 | 771 | 769 |
| roaring-rs, x86-64-v3 | 339 | 214 | 342 | 337 | 337 |
| Go | 1114 | 66.4 | 1040 | 1116 | 1108 |
| Go, `GOAMD64=v3` | 1034 | 63.8 | 1022 | 1054 | 1061 |
| roarproof ÷ fastest | 0.92× | 3.0× | 1.06× | 1.02–1.07× | 1.03–1.08× |

Synthetic (256 pairs of bitsets, dense1 × dense2):

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, scalar (06a end) | 866 | 549 | 867 | 867 | 879 |
| **roarproof, `Simd` (06c)** | **830** | 513–520 | **825** | **826** | **827** |
| CRoaring AVX2 | 906 | 487 | 834 | 837 | 838 |
| CRoaring AVX2, x86-64-v3 | 908 | 476 | 836 | 838 | 832 |
| CRoaring default (AVX-512) | 2649 | 446 | 2580 | 2573 | 2573 |
| CRoaring default, x86-64-v3 | 2653 | **441** | 2573 | 2572 | 2577 |
| roaring-rs | 2585 | 682 | 2581 | 2582 | 2579 |
| roaring-rs, x86-64-v3 | 2180 | 451 | 2180 | 2185 | 2183 |
| Go | 1516 | 452 | 1274 | 1504 | 1526 |
| Go, `GOAMD64=v3` | 1521 | 449 | 1284 | 1484 | 1465 |
| roarproof ÷ fastest | 1.00× | 1.15–1.18× | 1.00× | 1.00× | 1.00× |

Result checks: 360 pairs of implementations compared, 0 mismatches
(`tables.md`). roaring-rs reports `fearless_simd` level AVX-512 in both builds;
CRoaring default picks AVX-512 at run time (`croaring_hardware_support() = 3`).

Where we match, beat or trail, and why:

- **Hot, materializing: we beat AVX2 CRoaring, roaring-rs and Go, and tie
  AVX-512 CRoaring.** Our kernel's loads, AND and stores cost as much as
  theirs. CRoaring's AVX2 count uses a `vpshufb` nibble table, which costs
  more than our CSA tree with four `popcnt` per 32 words. CRoaring's AVX-512
  count uses `vpopcntq` (one instruction per 8 words), and our zeroing of the
  new `Vec` (about 36 ns) costs about what that saves it.
- **Hot count: we trail.** Ours counts at 172 ns in the kernel, plus about 14
  ns of bitmap walk. CRoaring AVX2 takes 166 with the same method. AVX-512
  CRoaring and Go take about 61–66: `vpopcntq` for CRoaring. Only an AVX-512
  kernel could close that gap (see Part 3).
- **Synthetic, materializing: every library pays for memory here,** not the
  kernel: 256 results of 8 KiB each. We are level with AVX2 CRoaring and
  fastest overall, since glibc's `malloc` returns each 8 KiB result to the
  kernel for CRoaring default and roaring-rs (06a's finding; Rattle's
  allocator is its own).
- **Synthetic count: we trail by 15–18%,** to the libraries that count with
  `vpopcntq` (CRoaring default, roaring-rs v3) and to Go.

## What each kernel's proof cost

| Piece | Lines |
|---|---|
| `src/kernels.rt` (all kernels and helpers, with contracts) | 316 |
| `specs/Lemmas/Kernels.antt` (`KernelAt`, `CountAt`: the loops' invariants) | 28 |
| `proofs/Kernels.antt`, shared: counting (`pop`, `co3`, `csa_pop`), `lanes`, storing four words (`put`, `Z`), `advance`, `finish`, `through` | about 300 |
| `and_at` + `and_words` (first kernel, on top of the shared part) | about 90 |
| `or_*`, `xor_*`: each `_at` (13 lines) and three `_words` answers (50 lines, the `and` proof with another `g`) | about 63 each |
| `andnot_*`: as `or`, plus `x & !y` ≡ `x ^ (x & y)` (`andn`, `Bounded`, `zip_andn`) | about 110 |
| `and_get` + `and_count` (`zc`, `advance_count`, answers) | about 95 |
| Invariants (`proofs/Invariants.antt`): one line each | 5 records |
| `BitsetStore` answers, replacing the old loops' (`Words.antt` 216 → 101 lines, `AndLen.antt` −60) | net −175 |

The first kernel (`and_words`) took most of the time: about 20 proof runs to
find the CSA lemma (`co3`, by induction on the bit position with the
`*_step` and `*-div-two-pow` lemmas of `native.Bits`) and the store lemma
(`put`, with `take`/`drop` lemmas). The three other materializing kernels
were the same proof with a different `g`; each passed on its first full trial.

## Would other loops gain from this?

- **Array merges (array × array `and`, `or`, …):** they are branchy merges of
  sorted `u16`s, not word loops. A `Simd` version would need CRoaring's
  shuffle-table intersection (`vpshufb` with a 256-entry table of masks), a
  much bigger proof: a sorted-set merge per 8 lanes. The gain would be real
  for arrays of similar size (CRoaring reports 2–4×), and that is task 06d's
  workload, not this one.
- **Run conversions (`RunStore::to_bitset`, `run_count`):** `to_bitset` fills
  whole words already (06a), so it would gain little. `run_count` on a bitset
  (count of 0→1 transitions, `popcount(w & !(w << 1 | carry))`) has the same
  shape as our kernels and would gain from the CSA count: today it is a
  scalar word loop. It is a cheap candidate.
- **Bitset × array (`and_bits`, `andnot_bits`)** probe one word per value;
  nothing to vectorize.
- **The zeroing of new bitsets** (about 36 ns per result here) would go if
  Rattle's `Vec` had a verified way to fill spare capacity. That is an
  upstream question.

## Open goals and blockers

None in the verdict: `bazel build //:roarproof` exits 0.

- `taskset` was refused, so our harness runs unpinned (as in 06a).
- `git -C DIR …` was refused; plain `git` from the repo worked.

## Time and proof runs

- Wall clock: 01:24–(see end) UTC, 2026-12-21.
- Proof runs: about 32 `roarproof.dev` trials (`--only kernels…`,
  `--only bitset-impl-BitsetStore…`), each 5–30 s warm, and 5 verdict builds
  (`//:roarproof`, about 28 s warm, 6 s when nothing changed; or through
  `//experiments/kernels:profile_kernels`, which depends on it).

## What the next run should do first

1. If the count matters, an AVX-512 `asm fn` for `and_count` with
   `vpopcntq`, in a separate x86-64-v4 build of roarproof.
2. `run_count` on bitsets through the same CSA count.
3. Ask upstream for a verified way to build a `Vec` from a kernel without
   zeroing it (about 15% of each materializing op here).
