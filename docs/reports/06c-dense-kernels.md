<!-- SPDX-License-Identifier: Apache-2.0 -->

# Task 06c: dense kernels with `Simd`

Branch `agent/06c-dense-kernels-20261221T012420Z`, from `1165309` (main, with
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
- Part 3: no AVX2 `asm fn` (by the 10% rule, `Simd` is enough). The optional
  AVX-512 one is done: `kernels::and_count_v4`, an `asm fn` with `vpandq` +
  `vpopcntq`, its machine code proved against `and_count`'s contract
  (`proofs/CountV4.antt`). It runs in a separate build, `//:roarproof.avx512`,
  where the hot `and` count drops from 186 to 73 ns (CRoaring default: 61) and
  the synthetic one to 452 (CRoaring default: 446). See
  [Part 3](#part-3-asm-fn).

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
- `kernels::and_count_v4` (`asm fn`, for
  `x86-64-v4+vbmi2+vnni+vpopcntdq`): its 19 instructions of machine code
  (`vpxorq`, then a loop of `vmovdqu64`, `vpandq`, `vpopcntq`, `vpaddq` over
  eight words a step, 128 steps, then the eight lane sums are added) return
  in `eax` the same `length (words_values 0 (zip_words bit_and a b))`, for
  every two 1,024-word inputs. The proof
  (`kernels-and_count_v4-asm-by_hand`, `proofs/CountV4.antt`) is a loop
  invariant on the turn number `m`: `rax ≡ 8 m`, and lane `k` of `zmm1`
  holds `S k m`, the count of set bits of words `8 j + k`, `j < m`. The
  final adds are `reduce`. Its reference body is `and_count(a, b)`, which is
  what runs in every other build.
- `BitsetStore::and`, `or`, `xor`, `andnot`, `and_len`: their unchanged task
  04/06a contracts, now through the kernels (`proofs/Words.antt`,
  `proofs/AndLen.antt`). `and_len` calls `and_count_v4`.

`bazel build //:roarproof.avx512` exits 0 too (warm, 29 s;
`infra/scripts/measure.sh warm //:roarproof.avx512`). That is the same
library built for `x86-64-v4+vbmi2+vnni+vpopcntdq`, where the machine code
runs. Its verdict says it applies to that processor only. `bazel build //...`
also exits 0 (the `.avx512` targets are `manual`), with a note that in those
builds `and_count_v4`'s body runs and not its machine code.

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

**AVX-512 (optional part): done, for the count.** The count was where we
trailed, by 3× to CRoaring default's `vpopcntq` loop. `kernels::and_count_v4`
is that loop as an `asm fn`: AND eight words (`vpandq` with a memory
operand), `vpopcntq`, add into eight lane sums, then add the lanes. Its
`for` processor is `x86-64-v4+vbmi2+vnni+vpopcntdq`. The new library target
`//:roarproof.avx512` and the harness
`//experiments/bench/roarproof:bench_roarproof.avx512` are built with that
processor (both `manual`). Every other build runs its proved reference body,
`and_count`. So the default build's numbers in Part 4 are unchanged.

Dense workload, `bench_roarproof.avx512 suite DIR dense 7`
(`docs/bench/results-06c/roarproof-avx512.txt`), against CRoaring default
from the same session:

| ns per pair | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| Hot, roarproof `Simd` (x86-64-v3) | 250 | 186 | 251 | 240–252 | 241–253 |
| **Hot, roarproof.avx512** | 254 | **73.1** | 239 | 239 | 239 |
| Hot, CRoaring default (AVX-512) | 272 | 61.2 | 237 | 234 | 235 |
| Synthetic, roarproof `Simd` | 830 | 513–520 | 825 | 826 | 827 |
| **Synthetic, roarproof.avx512** | 835 | **452** | 832 | 841 | 833 |
| Synthetic, CRoaring default | 2649 | 446 | 2580 | 2573 | 2573 |

- The hot count is 2.5× faster than our `Simd` one. It still trails CRoaring
  default by about 12 ns (1.20×). I did not profile where those go. The
  candidates are our single accumulator (one serial `vpaddq` chain of 128
  adds), the bitmap walk around the call, and running unpinned. Unrolling by
  two with two accumulators is a cheap try (one more sum in the invariant).
- Synthetic: 1.01× CRoaring default, and level with Go (452). The count is
  memory-bound here, so every `vpopcntq` library lands at 441–452.
- The materializing operations are the same `Simd` kernels in both builds,
  and within noise (239–254 against 240–253 hot).
- Result checks against CRoaring default and Go: 30 pairs, 0 mismatches.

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
| roarproof.avx512 (Part 3) | 254 | 73.1 | 239 | 239 | 239 |
| roarproof (x86-64-v3) ÷ fastest | 1.00× | 3.0× | 1.06× | 1.02–1.07× | 1.03–1.08× |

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
| roarproof.avx512 (Part 3) | 835 | 452 | 832 | 841 | 833 |
| roarproof (x86-64-v3) ÷ fastest | 1.00× | 1.15–1.18× | 1.00× | 1.00× | 1.00× |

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
  CRoaring and Go take about 61–66: `vpopcntq` for CRoaring. The AVX-512
  `asm fn` closes most of that gap (73 ns, Part 3).
- **Synthetic, materializing: every library pays for memory here,** not the
  kernel: 256 results of 8 KiB each. We are level with AVX2 CRoaring and
  fastest overall, since glibc's `malloc` returns each 8 KiB result to the
  kernel for CRoaring default and roaring-rs (06a's finding; Rattle's
  allocator is its own).
- **Synthetic count: we trail by 15–18%,** to the libraries that count with
  `vpopcntq` (CRoaring default, roaring-rs v3) and to Go. The `.avx512` build
  gets to 1.01×.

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
| `and_count_v4` `asm fn` (`src/kernels.rt`, with contract and reference) | 48 |
| `proofs/CountV4.antt`: lane sums `S`, `T`, `step_eq` (one turn's `vpandq`+`vpopcntq` lanes), `reduce` (the final adds), the `Progress` invariant, `by_turns`, `exit` | 335 |
| `and_count` made `#[total]` (needed by the `asm fn` reference): a loop measure in Invariants | 1 |

The first kernel (`and_words`) took most of the time: about 20 proof runs to
find the CSA lemma (`co3`, by induction on the bit position with the
`*_step` and `*-div-two-pow` lemmas of `native.Bits`) and the store lemma
(`put`, with `take`/`drop` lemmas). The three other materializing kernels
were the same proof with a different `g`; each passed on its first full trial.

The `asm fn` took about 18 trials, from 02:11 to 02:25 by the commit times. The arithmetic
(`S`, `step_eq`, `reduce`) went quickly. The time went into the
`RattleAssembly` proof style. The loop's exit state has to be named by a
label (`label finish` in the machine code, and `exit : … → From this finish
s c`), because the `_` states in a branch unify against a rigid `From`, not
against a computed `Block`. Also, `m + 1` does not reduce to `suc m` inside
`S`, so `S_suc`/`T_suc` go through `ap`.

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

None in the verdict: `bazel build //:roarproof` and `bazel build
//:roarproof.avx512` exit 0. No `unproved`, `axioms` or `proved = False`
were added.

- The `.avx512` verdict holds only for `x86-64-v4+vbmi2+vnni+vpopcntdq`
  (Rattle's processor name, which includes VBMI2 and VNNI). A CPU with
  `vpopcntdq` but without those isn't covered by it.

- `taskset` was refused, so our harness runs unpinned (as in 06a).
- `git -C DIR …` was refused; plain `git` from the repo worked.

## Time and proof runs

- Wall clock: 01:24–02:31 UTC, 2026-12-21, about 1 h 7 min of the 6 h.
- Proof runs: about 50 `roarproof.dev` trials (`--only kernels…`,
  `--only bitset-impl-BitsetStore…`), each 5–30 s warm (a typical one is
  about 15 s), and about 9 verdict builds (`//:roarproof` and
  `//:roarproof.avx512`, about 28–29 s warm, 6 s when nothing changed; or
  through `//experiments/kernels:profile_kernels`, which depends on it), plus
  one `bazel build //...` (8 s, cached).

## What the next run should do first

1. Decide whether `//:roarproof.avx512` should be a supported build (in CI,
   in the bench protocol beside CRoaring default) or stay `manual`. If it
   stays, try two accumulators in `and_count_v4` for the last 12 ns hot.
   `proofs/CountV4.antt`'s `Progress` record is the template for any other
   `asm fn` loop.
2. `run_count` on bitsets through the same CSA count.
3. Ask upstream for a verified way to build a `Vec` from a kernel without
   zeroing it (about 15% of each materializing op here).

## Review notes (added at review, 2026-12-21)

- **Verdict, independently:** a fresh clone of `30db880` on the dev box, with no
  disk cache, `bazel build --define checked=off //...`: exit 0 in 5 min 3 s.
  Then `//:roarproof.avx512` and its harness, also with `checked=off`: exit 0.
- **Planted bugs:** all refused.
  - `csa`'s carry with `u & b` for `u & c`;
  - `or_words`' final sum counting `fours` twice instead of four times;
  - `andnot_at` without its `!`;
  - `and_count_v4`'s loop stopping one turn early (`cmp rax 1016`). Both the
    AVX-512 build and the default one refuse it, so the default verdict checks
    the machine code's proof too, although the reference body runs there.
- **Contracts:** the 132 public functions of `main` are unchanged, and existing
  spec files gained only the line that lists the new one.
- **Pinned rerun** (`docs/bench/results-06c/review/`): every harness on the full
  suite, one at a time under `taskset -c 2`; 3,885 result checks, 0 mismatches,
  and the AVX-512 build's results equal the default build's. It confirms this
  report's in-cache numbers.
- **What the report missed: on 256 pairs the kernels are slower than the code
  they replaced.** The report compares with 06a's numbers, from another
  session. Side by side on one box, three pinned rounds each
  (`review/before-after.txt`), `and`, `or`, `xor` and `andnot` went from
  760–764 to 823–834 ns, and the count from 474 to 512. The count allocates and
  zeroes nothing, so zeroing the result can't be the whole reason. The cause
  isn't known. We still lead the libraries on the four that build a result.
- **`encode_sorted` moved on some run-heavy sets,** although its source didn't
  change: 1.36 times the old time on census-income_srt, 1.27 on dimension_033
  and 1.20 on weather_sept_85_srt, against 0.88 on wikileaks-noquotes_srt. It is
  repeatable, so it comes from how the compiler laid out or inlined the code.
  It still leads every library on all 15 inputs.
- **The overall number** (100 comparisons, every library build): 1.23 times the
  fastest rival's time, from 1.25 after 06b, with 45 wins, from 44. With the
  AVX-512 build in place of the default one: 1.22, 45 wins.
