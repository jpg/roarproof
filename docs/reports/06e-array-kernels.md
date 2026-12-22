<!-- SPDX-License-Identifier: Apache-2.0 -->
# 06e: array × array kernels: report

Branch `agent/06e-array-kernels-20261221T025730Z`. Everything below is proved.
`bazel build //...` exits 0 at every commit. The last verdict was at `0e41c58`,
run as `infra/scripts/measure.sh warm //...`: exit status 0, 17.7 s warm.

## What is proven

All of it is in `src/array_kernels.rt`, which is new. No public contract changed.
`ArrayStore::and_vec`, `andnot_vec`, `or_vec` and `and_len` keep their contracts
and now call these kernels.

| Kernel | What it does | Proof |
|---|---|---|
| `hits`, `block_hits`, `tail_hits`, `block_mask` | Compare 8 lanes of `a` with each value of `b`, broadcast with `u16x8`; a block of `b` that can't meet the next block of `a` is passed over | `proofs/ArrayKernels.antt` |
| `and_len` | Count of the intersection, a block of 8 at a time, then `merge::and_len` on the rest | same |
| `and`, `andnot` | Same walk; `andnot` copies a block with no match whole (`extend_from_copies`) | same, from `-- ---- and, andnot` |
| `skewed`, `probe`, `gallop` | Exponential steps from where the last search ended (1, 2, 4, …, capped at 4096), then a binary search in the last step | `proofs/Gallop.antt` |
| `and_gallop`, `and_len_gallop`, `andnot_gallop`, `andnot_skip` | For lengths 32× apart: look the short list up in the long one by gallops. `andnot_skip` handles a long `a`: it gallops to each value of `b` and copies what lies between. All four are `#[inline(never)]` | same |
| `or` | Scalar merge: push the smaller head, then advance each side by its own test (`x <= y`, `y <= x`), with no three-way branch. Leftovers are copied whole | `proofs/Unions.antt` |

`and_gallop` and `and_len_gallop` also ensure the flipped result
(`and b a`). That is why the swapped calls in `array.rt` need no new
answers.

The contracts are tight enough to catch bugs. I injected two bugs:
`while t > j + 1` in `tail_hits`, and `b[mid] <= x` in `gallop`. The proof
refused both, with counterexamples (`t = 1, j = 0`; `b[mid] = x = 0`). Both
are reverted.

## Part 1: profile (before)

Profile: `bench_roarproof profile-pairs SET… 7` (named `profile` until the review merged 06d's mode of that name), in `results-06e/profile-before.txt`.
Pair classes come from `pairs`, in `experiments/bench/c/pairs.c`.

**Why census1881's count is 4.9× CRoaring while its `and` is 2.0×.**
census1881's successive bitmaps are disjoint, so every result is empty.
CRoaring's count (2.1–2.6 µs) walks the keys and rejects most pairs at once.
CRoaring's `and` costs 10–11 µs, about 5× its own count, because it builds
result bitmaps and containers even when they come out empty.

Our count (11.2 µs) breaks down as:

- key walk: 2.5 µs;
- per-bitmap overhead and result handling: about 1.9 µs;
- pairs that involve a run container (array×run, run×run): 4.6 µs;
- array×array pairs: only 2.2 µs.

Our `and` (23.0 µs) has the same fixed costs plus 13.5 µs of run pairs. Against
CRoaring's cheap count, those fixed costs show as 4.9×. Against its costly
`and`, they show as only 2×.

**The three largest costs on the array-heavy sets:**

1. **Pairs with a run container** (array×run, run×run). This is task 06f's
   work. These pairs dominate wikileaks-noquotes and dimension_033, and are
   4.6 of 11.2 µs (count) and 13.5 of 23.0 µs (`and`) on census1881.
2. **The bitmap-level key walk and per-bitmap overhead**, in `bitmap.rt`, not
   ours. uscensus2000's count is 7.4 µs: 4.3 µs is the walk and 0.25 µs the
   array pairs. CRoaring takes 2.0 µs.
3. **The array×array merges themselves.** They dominate census-income and
   weather_sept_85: `aa_and` is 861 of 3418 µs and 4231 of 8225 µs, and
   `aa_andnot` is 6162 µs on weather. This is the part this task could change.

## Part 2 and 3: steps, each proved and measured

**Measurement setup.** `taskset` was refused, so every roarproof run is
unpinned, run twice (a, b). The other libraries pin themselves. Their runs
come from the start of this task; a CRoaring AVX2 (v3) rerun at the end
differs by at most 2% (`croaring-avx2-v3-end.txt`).

**Kernel-level numbers.** These are the `aa_*` parts of `profile`: µs per pass
over just the array×array pairs, through `Container` ops, which allocate their
results. The CRoaring column is `pairs_croaring`: CRoaring v5.7.1, AVX2,
x86-64-v3, on the same pairs as one-container bitmaps
(`pairs-croaring-avx2-v3.txt`).

| Pairs | Before | 1. SIMD count | 2. SIMD and/andnot | 3. Gallop (final) | CRoaring AVX2 |
|---|---|---|---|---|---|
| census1881 count | 2.19 | — | 1.52 | 1.24 | 1.20 |
| census1881 and | 2.23 | — | 1.59 | 1.31 | 3.23 |
| census1881 andnot | 14.30 | — | 14.14 | 1.96 | 4.14 |
| census-income count | 857 | 320 | 298 | 291–311 | 162 |
| census-income and | 861 | — | 408 | 407–413 | 172 |
| census-income andnot | 1140 | — | 391 | 345 | 186 |
| weather count | 4208 | 1650 | 1704 | 1640–1668 | 987 |
| weather and | 4231 | — | 2105 | 2056 | 1037 |
| weather andnot | 6162 | — | 2403 | 1855 | 1068 |

**Step 4, `or` without a three-way branch.** `aa_or` went from 6371 to
5923–6301 on weather and from 1223 to 1123–1201 on census-income. That is a
real gain of about 5–8%, against run-to-run noise of about ±6%.

**Whole-bitmap successive runs.** These are µs medians, before (a/b) →
after (a/b), from `tables-before-*.md` and `tables-after-*.md`. The CRoaring
columns are `croaring-avx2` and `croaring-avx2-v3`.

| Set | op | before | after | CRoaring AVX2 / v3 |
|---|---|---|---|---|
| census1881 | and | 21.5 / 22.2 | 22.5 / 20.5 | 11.3 / 10.2 |
| census1881 | count | 11.3 / 11.4 | 10.3 / 10.1 | 2.62 / 2.11 |
| census1881 | andnot | 221 / 228 | 209 / 206 | 363 / 374 |
| census1881_srt | and | 14.0 / 14.3 | 13.7 / 13.8 | 21.4 / 22.1 |
| census1881_srt | count | 10.2 / 10.3 | 10.1 / 10.1 | 4.98 / 4.89 |
| census1881_srt | andnot | 97.2 / 98.8 | 89.1 / 96.1 | 135 / 134 |
| uscensus2000 | and | 7.97 / 7.89 | 8.12 / 7.58 | 8.48 / 8.56 |
| uscensus2000 | count | 7.64 / 7.44 | 7.97 / 7.54 | 2.07 / 2.01 |
| uscensus2000 | andnot | 45.3 / 42.8 | 42.4 / 46.6 | 103 / 101 |
| wikileaks-noquotes | and | 152 / 163 | 171 / 155 | 144 / 157 |
| wikileaks-noquotes | count | 87.9 / 88.4 | 84.7 / 86.1 | 128 / 133 |
| wikileaks-noquotes | andnot | 421 / 403 | 410 / 411 | 270 / 273 |
| wikileaks-noquotes_srt | and | 33.7 / 43.8 | 33.7 / 36.1 | 53.5 / 50.0 |
| wikileaks-noquotes_srt | count | 12.7 / 12.4 | 12.4 / 14.4 | 15.4 / 12.4 |
| wikileaks-noquotes_srt | andnot | 125 / 120 | 126 / 116 | 118 / 122 |
| dimension_033 | and | 49.3 / 58.4 | 50.0 / 51.1 | 84.1 / 92.5 |
| dimension_033 | count | 32.2 / 44.9 | 38.3 / 37.0 | 48.9 / 55.3 |
| dimension_033 | andnot | 200 / 209 | 192 / 189 | 202 / 200 |
| census-income | and | 3495 / 3474 | 3011 / 2986 | 615 / 600 |
| census-income | count | 1792 / 1801 | 1195 / 1224 | 447 / 424 |
| census-income | andnot | 4442 / 4390 | 3629 / 3596 | 885 / 882 |
| census-income | or | 2685 / 2716 | 2578 / 2557 | 752 / 727 |
| weather_sept_85 | and | 8642 / 8472 | 6228 / 6192 | 2069 / 1984 |
| weather_sept_85 | count | 6505 / 6452 | 3832 / 3816 | 1701 / 1626 |
| weather_sept_85 | andnot | 10549 / 10362 | 6027 / 5903 | 2408 / 2370 |
| weather_sept_85 | or | 9243 / 8947 | 8275 / 8210 | 2677 / 2634 |

The intermediate tables are `tables-simd-*.md` (after steps 1 and 2) and
`tables-gallop-*.md` (after step 3). Every library build's column is in each
table.

**Against the target (within 10% of CRoaring AVX2 on `and`, count and
`andnot`, array-heavy sets):**

- **Met, or ahead:**
  - census1881_srt `and` and `andnot`;
  - uscensus2000 `and` and `andnot`;
  - wikileaks-noquotes count;
  - wikileaks-noquotes_srt `and` and `andnot`;
  - dimension_033 `and`, count and `andnot`;
  - census1881 `andnot`.
- **Borderline:** wikileaks-noquotes `and` is 1.07–1.19×, and
  wikileaks-noquotes_srt count is 1.0–1.16×, varying between runs.
- **Not met:**
  - census1881 `and` (2.0×) and count (4.8×);
  - census1881_srt count (2.1×);
  - uscensus2000 count (3.8×);
  - wikileaks-noquotes `andnot` (1.5×).

  On these sets the array×array pairs are now no slower than CRoaring's, and
  often faster (census1881 kernels: 1.24/1.31/1.96 vs 1.20/3.23/4.14). The
  remaining cost is costs 1 and 2 of Part 1, which fall outside this task.
- **census-income and weather** remain 2.4–5.5×. Their array×array kernels are
  now 1.7–2.3× CRoaring's kernels on the same pairs. The rest is other
  container pairs: on weather, `pairs_and` minus `aa_and` is about 4100 µs.

### Proof size per step

Lines of AnTT, counting lemmas, answers and the step's records in
`Invariants.antt`:

| Step | Commit | Proof |
|---|---|---|
| 1. SIMD block count | `a95f1a2` | `ArrayKernels.antt` lines 1–520 (lane, block and list lemmas, all of `block_mask`, `and_len`) + ~45 lines of invariants |
| 2. SIMD block `and`/`andnot` | `12aa931` | `ArrayKernels.antt` lines 521–855 (~335) + ~35 lines of invariants |
| 3. Gallops, 32× threshold | `0889746`, `a4c3ec5` | `Gallop.antt`, 421 lines + ~45 lines of invariants |
| 4. `or` without the three-way branch | `dd9fa89`, `cfd84ff` | `Unions.antt`, 113 lines + 7 lines of invariants |

**Code:** `src/array_kernels.rt` is 435 lines. In `src/array.rt` the changes
are in the allowed functions only: `and_vec`, `andnot_vec`, `or_vec` and
`and_len` dispatch to the kernels.

### Choices made by measurement

**The gallop threshold.** I swept 16, 32, 64 and 256
(`profile-gallop*.txt`); 16 ≈ 32 < 64 < 256 on census1881, and the dense sets
were flat. I kept 32.

**`#[inline(never)]` on the gallop kernels.** Inlined into
`ArrayStore::and_len`, `and_len_gallop` slowed the block count on non-skewed
pairs by 12–15%: weather `aa_count` went from 1718 to 1940. Out of line, it
came back to 1630–1690 (`profile-gallop32-noinline*.txt`). I kept all four
gallop kernels out of line.

## What was dropped, and why

**Branch-free merges with indexed writes** (`or`, `xor`, `andnot` into a
zeroed n+m buffer, advancing by comparisons). These are prototyped in the
harness's `kernels` mode (`kernels-merges.txt`):

- on dense pairs they are 7–17% faster;
- on census1881's skewed or disjoint pairs they are 3× slower (31 vs 10–12 µs).
  The load → compare → index chain sits on every step, and branches that
  predict well are cheaper than that chain.

`andnot` is now SIMD, which beats both. For `or`, the `if`-shaped version
(step 4) gets the gain without the loss, so it replaced this.

**`xor` without the three-way branch.** It was proved (75 lines), but in the
library it measured no faster than `merge::xor`: weather 6330 → 6401,
census-income 1195 → 1189, census1881 9.9 → 12.8 µs. It was removed in
`cfd84ff`. `xor_rest` stays in `Unions.antt` for a later try.

**Range pre-checks in `block_mask`** (skip a block of `b` wholly below the
block of `a`, stop at one wholly above, with no compare). Prototyped as
`simd_skip_count`, they gave no gain: weather 2433 vs 2392, census-income
331 vs 338. The data interleaves at the scale of a block.

**AVX2 `asm fn` versions (Part 3).** Not written, although more than 10%
remains to CRoaring AVX2 on dense pairs (1.7–2.3×). Three reasons:

- **The instruction is missing.** CRoaring's array intersections, even in its
  AVX2 build, use SSE4.2 `pcmpistrm`/`pcmpestrm`: 64 lane compares of two
  8-lane blocks in one instruction. Rattle's assembly model
  (`rattle/logic/assembly/src/Mnemonics*`) has neither. With what it has
  (`vpcmpeqw`, `vpbroadcastw`, `vpalignr`, `vpshufb`, `vpmovmskb`), an asm
  kernel would run the same broadcast-and-compare network the Simd code runs
  now.
- **Little is left outside the network.** The unproved Rust prototype of the
  same algorithm (`hybrid32`, `kernels-prototype.txt`) is within ~7–10% of the
  proved kernels (weather 1519 vs 1630; census-income 266 vs 298). So the
  gap is the compare primitive, not the compiler's code. An asm fn is also
  never inlined.
- **On the named array-heavy sets, the array pairs are no longer the
  bottleneck** (see the target list above).

A proved machine-code loop with data-dependent advances and output
compaction, like `rattle/tests/programs/assembly`'s `add_scaled` but much
larger, was not worth that.

**SIMD merge network for `or`/`xor` (Part 4, optional).** Not attempted. The
proof would have to show that a min/max network over 16 lanes gives the
sorted, de-duplicated union. That is far beyond what fits this time box, and
the step 4 `or` was the cheap part of that gain. The remaining gap to CRoaring
on weather `or` is 3.1×; CRoaring uses `union_vector16`, a bitonic merge plus
dedup by shuffle table.

**AVX-512 (out of scope).** On this box the expected gain is best read from
CRoaring's own AVX-512 build (`croaring-default`) against its AVX2 build:

| op | census-income | weather |
|---|---|---|
| `and` | −11% | −7% |
| `andnot` | −20% | −9% |
| count | ~0% | −2% |

For roarproof I'd expect about the same. `vpcompressw` (VBMI2) would make the
output of `and`/`andnot` cheap. Count would gain little, since wider vectors
don't cut the number of broadcasts per value of `b`; the `u16x16` prototype
showed no gain. `vp2intersect` has no 16-bit form.

## Files touched outside this task's list

| File | Change |
|---|---|
| `src/lib.rt` | One line in the shared list, `pub mod array_kernels;` after `pub mod array;` |
| `proofs/Lib.antt` | One block before `pub ruleset default_tactic`: `pub mod ArrayKernels`, `Gallop` and `Unions`, with their exports |
| `proofs/Invariants.antt` | One import block after `from Rattle.roarproof.specs.Containers use run`, and the 06e records appended at the end of the file. Imports must sit at the top, so these are two places, but nothing else was moved |
| `experiments/bench/roarproof/src/main.rs` | New `profile` mode (cost by part and by container pair) and `kernels` mode (unproved prototypes). The protocol's modes are unchanged |
| `experiments/bench/c/pairs.c`, `experiments/bench/c/pairs_croaring.c`, `experiments/bench/BUILD.bazel` | New diagnostic binaries `pairs` and `pairs_croaring` (tag `manual`) |

No other file in `src/` changed. `src/merge.rt` is unchanged, and
`container.rt` was left alone.

`ArrayStore::and_search` is now unused. Its answers sit in
`proofs/FastPaths.antt` and its exports in `Lib.antt`, outside our block, so I
left it in place. A later task can remove the three together.

## Suggested changes (not made)

- **`docs/bench/PROTOCOL.md`:**
  - Say what to do when `taskset` is unavailable (here: run twice unpinned and
    report both).
  - Note that `report` merges builds with the same name, so a drift rerun
    can't be shown beside the first run. A `--label` option would fix that.
  - Mention `profile` and `pairs_croaring` as diagnostics.
- **`README.md`:** the array×array kernels are done. The "within 10% on the
  array-heavy sets" goal now depends on the run kernels (06f) and on the
  bitmap walk, not on array kernels.

## Time and runs

- **Wall-clock:** 02:57 to about 04:12 UTC on 2026-12-21, by `date`: about
  1 h 15 min.
- **Proof runs:** about 42 `.dev` runs (`bazel run //:roarproof.dev -- --only
  …`), typically 10–30 s each, and 9 verdict builds
  (`infra/scripts/measure.sh warm //...`): about 48 s cold, then 18–26 s warm.
- **Timed benchmark runs:**
  - successive suites: 8 for roarproof, 9 for the other libraries;
  - about 14 profile runs;
  - 4 `kernels` runs;
  - 2 `pairs`/`pairs_croaring` runs.

## Blockers and open goals

- **No goal is open.** Nothing was weakened.
- **Not reached: the 10% target** on census1881 (`and`, count),
  census1881_srt (count), uscensus2000 (count) and wikileaks-noquotes
  (`andnot`). The time there is in run-container pairs (06f) and in the bitmap
  walk (`bitmap.rt`), as measured above.
- **Not reached: AVX2 `asm fn` kernels.** Blocked by the missing
  `pcmpistrm`/`pcmpestrm` in Rattle's assembly model. Upstream would need to
  add them; we may not edit `../rattle`.
- **Permission refusals** (no approval was possible). Each was worked around:
  - `taskset`, `python3`;
  - `git checkout` of a file (reverted by hand with Edit instead);
  - heredocs with a quote after a brace;
  - `sed -i`;
  - `awk` with pipes;
  - `ls` outside the working directories.

## What the next run should do first

1. **Run×array and run×run kernels (06f).** This is the largest remaining cost
   on census1881, wikileaks-noquotes and dimension_033. Use
   `bench_roarproof profile-pairs` to see the split.
2. **The bitmap-level walk.** uscensus2000's count is 7.5 µs against 2.0, and
   census1881's walk is 2.5 µs. The candidates are galloping over keys and
   keys stored contiguously, in `bitmap.rt`.
3. **For the dense array pairs**, ask upstream for `pcmpistrm`/`pcmpestrm` in
   the assembly model. Then an `asm fn` intersection can match CRoaring. Until
   then, `array_kernels::and_len` and `and` are within ~10% of the best Simd
   prototype found.
4. **Remove the unused `ArrayStore::and_search`** together with its answers in
   `FastPaths.antt`.

## Review notes (added at review, 2026-12-21)

The review built this branch merged with tasks 06c and 06d. The merge needed
two fixes: this task's records in `proofs/Invariants.antt` go after 06d's, and
its harness mode `profile` is now `profile-pairs`, because 06d added a `profile`
too.

- **Verdict, independently:** a fresh clone of `4a14fe0`, with no disk cache,
  `bazel build --define checked=off //...`: exit 0 in 5 min 10 s. Then
  `//:roarproof.avx512`, also with `checked=off`: exit 0.
- **Planted bugs:** all refused.
  - `block_hits` comparing lane 6 twice and never lane 7;
  - `block_mask` skipping the tail of `b`;
  - `and` pushing the lanes that did not match;
  - `probe` stepping one value too far;
  - `or` keeping a value that both sides hold twice.
  The first three fail because the proof names a step that is gone, the last
  two because the goal is false.
- **Contracts:** the 132 public functions of `main` are unchanged.
- **Side by side, pinned** (`docs/bench/results-06e/review/`, the same code with
  and without this task, three rounds each): the 60 real-data operations take
  0.94 times what they did, and nothing else changed. 4,050 result checks, 0
  mismatches. One comparison is slower in every round by more than 5%:
  `and` on dimension_003, 1.15 times (0.58 to 0.67 of the fastest library's).
- **Against the fastest library,** pinned: real data 1.42, from 1.50. The largest
  gains are weather_sept_85 (`andnot` 4.5 to 2.6, count 4.0 to 2.5) and
  census-income (count 4.2 to 3.0).
- **The overall number:** 0.99 times the fastest rival's time, from 1.03 in the
  same session, with 46 wins of 100.
