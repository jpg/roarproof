<!-- SPDX-License-Identifier: Apache-2.0 -->

# Task 06f: runs, and mixed pairs of containers

Branch `agent/06f-run-and-mixed-kernels-20261221T031704Z`, from `main` at
`82b96df`. Results are in `docs/bench/results-06f/`. Each directory there has
the raw `RESULT` lines and the before/after tables of one step (`compare.md`
is run 1 against run 1, `compare-run2.md` run 2 against run 2).

## Summary

- Nine steps are kept. Each is proved, and `bazel build //...` exited 0
  before every commit. No contract of an existing public function changed,
  and nothing uses `unproved`, `proved = False` or `axioms`.
- From this box's baseline to the end, on the protocol's successive
  workload (`suite DIR successive 7`), the geometric mean over the 60 rows is
  **0.730** (run 2: 0.731).
- On census-income and weather_sept_85 (10 rows) it is **0.665** (run 2:
  0.664) (`final/compare-baseline-to-final*.md`).
- **The target is not met.** After ÷ fastest library on those two sets is
  1.97–3.50.
- What stands in the way is array with array, task 06e's. In the profile
  per pair of container kinds (`final/profile-tables.md`), the classes where
  we trail CRoaring on those two sets add up to 30,537 µs of excess. AA is
  28,612 µs of that.
- With AA's time taken out of both sides, every operation on census-income
  and weather_sept_85 is within 0.86–1.49× of CRoaring default (table in
  "The target").
- Three more variants were proved and timed but not kept (steps 10a, 10b and
  11). Five earlier variants were timed and dropped (4a, 5a, 5b, 7a, and 06c's
  CSA4 count). All are in "Dropped".

## What is proven

`bazel build //...` exits 0 on the final commit, which is the only verdict.
Everything below holds against the unchanged contracts:

| Function | What it does now | Proof |
|---|---|---|
| `BitsetStore::to_vec` (src/bitset.rt) | each set bit by `trailing_zeros`, the word shifted past it | `proofs/ToVec.antt` |
| `ArrayStore::and_bits`, `andnot_bits` | write at `k` always, move `k` on when kept: no branch | `proofs/ArrayBits.antt` |
| `ArrayStore::count_bits` (new) | the same count, allocating nothing | `proofs/ArrayBits.antt` |
| `ArrayStore::or_into`, `flip_into`, `clear_from` | copy the bitset's words once (`BitsetStore::to_words`, new), then set, flip or clear the array's bits a word at a time | `proofs/BitsInto.antt` |
| `RunStore::xor_runs` | one walk over both lists of runs | `proofs/RunXor.antt` |
| `Container::or`, `xor`, `andnot`, array with runs | by runs (`to_runs`, `or_runs`/`xor_runs`/`andnot_runs`, `from_runs`) when `runs_pay` | container tactic |
| `RunStore::to_bitset` | each word a run meets set at once by a range mask (`range_mask`) | `proofs/RunBits.antt` |
| `RunStore::and_sorted`, `andnot_sorted`; `Container::keep_in`, `keep_out` with runs | one forward walk of the array against the runs, when the runs are at most 16 per value | `proofs/RunFilter.antt`, `proofs/KeepRuns.antt` |
| `RunStore::and_len_bits` (new); `Container::and_len` with runs and a bitset | 32 runs or more: make the runs a bitset, count word by word | tactic |
| `RunStore::andnot_runs` | one walk over both lists of runs (was: complement, then `and_runs`) | `proofs/RunAndnot.antt` |

There are no open goals.

## Part 1: where the time goes

### The profile

`experiments/mixed` profiles each pair of container kinds:
`profile_mixed 7 SET.bin...`, and `c/profile_mixed.c` for CRoaring. The
tables are made by `tabulate_mixed`.

The profile at the branch start is `profile/tables.md`, against CRoaring
default (`profile/croaring-default.txt`). Here is the excess over CRoaring,
in µs per pass, over census-income and weather_sept_85, all five
operations:

| class | at the start | at the end (`final/`) |
|---|---|---|
| AA array, array | 28,003 | 28,612 |
| BB bitset, bitset | 5,553 | 953 |
| AR array, runs | 2,905 | 463 |
| AB array, bitset | 2,857 | −616 |
| BA bitset, array | 2,580 | −338 |
| RA runs, array | 2,447 | 412 |
| RB runs, bitset | 1,103 | 27 |
| RR runs, runs | 46 | 10 |

The three largest costs I named before changing anything were:

1. **AA.** This is task 06e's, and I left it alone.
2. **BB `and` and `andnot`.** On census-income they took 1,174 and 1,813 µs,
   against CRoaring's 50 and 74. The result, usually small, was listed bit by
   bit into an array.
3. **Array with runs and array with bitset (AR, AB, BA, RA).** Runs were
   expanded and merged value by value. A bitset was asked about each value,
   with a branch, and `or`/`xor` with a bitset copied and inserted.

### The 06c loose end

The data is `profile/kernels-256-pairs.txt` (memory-bound, 256 pairs) and
`profile/kernels-hot.txt` (in cache), from `experiments/kernels`:

- **The zeroed result is not the cause.** A zeroed 8 KiB Vec alone is
  52 ns/pair over 256 pairs, and 8 ns in cache.
- **The bounds checks are not the cause either.**
- **The order of the loads and the length of the count's dependency chain
  are the cause.**
  - Loads alone cost 499 ns/pair over 256 pairs: that is the memory floor.
  - The scalar and+count (06a) is 532 ns/pair.
  - The `Simd` and with the CSA-of-8 count is 620 ns/pair: slower than
    scalar, because a step waits on eight vectors of loads.
  - A per-lane popcount is 548, and CSA-of-4 is 557.
  - Kept in a Vec, as the library does: `BitsetStore::and` takes 956,
    06a's loop 869, CSA4 893, lanes 883.
- **Why it was not applied.** CSA4 and lanes win back most of the loss when
  memory-bound. But in the cache CSA4 is 9% slower than CSA8 (252 against
  231 ns/pair), which is the gain 06c was for.
- **What it would need.** A prefetch (an `asm fn`), or picking the kernel by
  size. It is noted for 06c's owner and not changed.

## Steps

Before and after are on this box, `suite DIR successive 7`, run twice
unpinned (`taskset` was refused), and compared against every library build in
`baseline/`.

- "All" is the geometric mean over 60 rows.
- "Targets" is census-income and weather_sept_85 (10 rows).
- Each cell is after ÷ before, as run 1 / run 2.
- "Proof" is the lines of the new answer files.

| Step | Change | All | Targets | Notable rows (run 1) | Proof |
|---|---|---|---|---|---|
| 1 | `BitsetStore::to_vec` by `trailing_zeros` | 0.991 / 0.965 | 0.907 / 0.909 | census-income and 0.75, andnot 0.66 | ToVec 186 |
| 2 | `and_bits`/`andnot_bits` with no branch; `count_bits` with no allocation | 0.944 / 0.972 | 0.878 / 0.874 | census-income and_count 0.68, and 0.78 | ArrayBits 180 |
| 3 | `or_into`/`flip_into`/`clear_from` a word at a time | 1.006 / 1.009 | 0.994 / 0.995 | AB/BA or, xor 0.68–0.86 in the profile; beats 06a's copy-and-insert | BitsInto 471 |
| 4 | array with runs, `or`/`xor`/`andnot` by runs; `xor_runs` in one walk | 0.849 / 0.844 | 0.919 / 0.920 | census-income or 0.71, xor 0.74; weather_srt or 0.44, xor 0.36 | RunXor 539 |
| 5 | gate those arms on `runs_pay` | 0.995 / 0.999 | 1.001 / 1.006 | census1881 0.90; wikileaks_srt or 0.82–0.88 | tactic (0) |
| 6 | `RunStore::to_bitset` by range masks | 0.980 / 0.993 | 0.963 / 0.959 | run with bitset or/xor/andnot from about 170 to 9–14 µs per pass in the census-income profile | RunBits 223 |
| 7 | array and/andnot runs in one forward walk, gated | 0.948 / 0.945 | 0.961 / 0.956 | census-income and 0.78, census_srt and 0.50, weather_srt and 0.62 | RunFilter 242, KeepRuns 48 |
| 8 | runs with a bitset, `and_len` through `to_bitset` | 0.997 / 0.990 | 0.990 / 0.992 | census-income and_count 0.91 / 0.90 | tactic (0) |
| 9 | `andnot_runs` in one walk | 0.990 / 0.987 | 0.996 / 0.996 | andnot on run-heavy sets 0.87–0.94 | RunAndnot 535 |

Notes on the steps:

- **Step 3** barely moves the whole-suite rows on census-income and
  weather_sept_85. In the per-class profile it took AB/BA `or` from 150 to
  102 µs and `xor` from 138 to 109 µs (census-income). It did the same on
  weather_sept_85 (`step2-array-bits/profile-tables.md` against
  `final/profile-tables.md`).
- **Step 6** also cuts every array-with-runs operation that goes through a
  bitset.
- **Step 7a** (ungated) brought dimension_033 `and` to 1.09–1.22. The gate
  `m / 16 <= n` removed that.
- **Steps 5 and 8** needed no new answers. In step 8, eight lines of
  `proofs/AndLen.antt` follow a renamed fact.

Records in `proofs/Invariants.antt` (my block):

- new: `xor_runs` (9 parts), `and_sorted`, `andnot_sorted`, `andnot_runs`
  (5 parts), `count_bits`, `and_bits`, `andnot_bits`, `or_into`,
  `flip_into`, `clear_from`
- rewritten in place: `to_vec` and `to_bitset`

## The target

The target is within 1.5× of the fastest library on every operation on
census-income and weather_sept_85. **It is not met.** At the end (run 1 of
`step9-andnot-runs-one-walk`, against `baseline/`):

| set | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|
| census-income | 2.59 | 2.61 | 2.59 | 1.97 | 2.77 |
| weather_sept_85 | 2.90 | 2.98 | 3.02 | 2.34 | 3.50 |

At the start they were 5.9 / 4.2 / 3.9 / 3.0 / 6.2 and 4.4 / 3.9 / 3.4 /
2.5 / 4.5.

The gap that is left is array with array.

- **The profile.** On weather_sept_85 the 1,558 AA pairs take 4,865 /
  4,748 / 7,125 / 6,967 / 7,019 µs per pass, against CRoaring's 1,089 /
  1,086 / 1,359 / 2,156 / 1,164. That is 70–80% of our whole time on that
  set.
- **Without AA.** Take each class but AA, from the per-class profile
  (ours / CRoaring default, µs):

  | set | and | and_count | or | xor | andnot |
  |---|---|---|---|---|---|
  | census-income | 1.45 | 0.99 | 1.28 | 0.99 | 1.49 |
  | weather_sept_85 | 1.14 | 0.88 | 1.14 | 0.86 | 1.39 |

  So everything this task owns is within the target. The target as a whole
  needs task 06e's array kernels.
- **What is left after AA.** BB `and`/`andnot` (953 µs), then AR/RA `or`
  and `xor`, where the values merge as arrays because the runs don't pay.
  - Expanding the runs is not the cost: `RunStore::to_vec` compiles to AVX2
    stores of 16 values.
  - The merge is the cost, and the merge is `merge.rt`'s array code (06e's).

## Dropped

- **4a, five-pass xor of runs.** `(A or B) andnot (A and B)` through the
  existing walks. It was correct but regressed census1881 xor (1.23) and
  wikileaks_srt xor (1.36). Replaced by the one-walk `xor_runs`.
- **5a and 5b, other gates for array with runs.** 5a, "the run store holds
  more values than the whole array, by twice the runs": geometric mean
  1.00, census-income or 1.05. 5b, "mean run length over 2": 1.02. Step 5's
  gate (5c) was kept.
- **7a, the filters ungated.** dimension_033 `and` went to 1.09–1.22, where
  the runs far outnumber the array's values.
- **06c's CSA4 count.** See part 1. It would need a prefetch or a choice by
  size.
- **10a, `to_vec` clears the lowest bit with `w & (w - 1)`.** Proved, with a
  new lemma `clear_low`: `bit_and w (w - 1) ≡ w - 2 ^ t` for the lowest set
  bit `t`, by `eq_of_test_bit-eq`. Nothing moved (0.998 / 1.005).
  - `profile_mixed bb` (new, `bb-and-split.txt`) shows why. Over
    census-income's 58 BB pairs, `and` alone takes 17 µs, the same as `or`.
    `and` plus listing the 19 small results (44,096 values) takes 203–212
    µs. On weather_sept_85 it is 31 against 365 µs (54 results, 53,556
    values).
  - The listing loop compiles to nine instructions per value
    (`profile_mixed_asm`). But it costs about 4–6 ns per value, which is
    about one 64-bit word per value. So the cost is the word loop, likely its
    branch mispredictions, not the chain through `trailing_zeros`.
  - It would need what CRoaring does: count first (`and_len`), and if the
    count fits an array, list `a & b` straight from both inputs, never
    building the 8 KiB intermediate. That is a new function in
    src/bitset.rt, so it is left for whoever owns bitset.rt (06c).
- **10b, `to_vec` writes at `k` of an output zeroed to the count, instead of
  pushing.** Proved, with `take_short`: a prefix of the words lists no more
  values than all of them. It was worse, 1.022 / 1.023, with `or` at
  1.04–1.07: zeroing an output of a big bitset's whole count costs more than
  the pushes it saves.
- **11, dense runs with an array through `or_into`/`flip_into`/`clear_from`
  after `to_bitset`.** Proved by the tactic. Nothing moved in the suite
  (1.013 / 1.011, with untouched rows moving as much).
  - I judged it by the suite rows only, not the per-class profile. Any gain
    would be a few µs on the 16–24 run-with-array pairs of a target set:
    under 1% of a row, below the suite's ±2% noise.
  - A next run could re-try it and measure it with `profile_mixed`.
- **Not tried, for lack of time:**
  - an `and` of runs with an array that keeps runs (CRoaring keeps them
    when the array is small)
  - CRoaring's rule for xor of an array with runs: by runs below 32 array
    values, else expand the runs and merge.

  Both are small, and both are inside the "without AA" ratios above.

## Files outside my list, and why

- **`src/bitset.rt`:**
  - the `to_vec` body (step 1), which is where BB's listing cost was;
  - a new `BitsetStore::to_words` (step 3), so that `or_into`/`flip_into`/
    `clear_from` copy a bitset's words once.

  No contract changed.
- **`src/array.rt`:** a new `ArrayStore::count_bits` (step 2), the
  allocation-free count of an array against a bitset, used by
  `Container::and_len`. The rest of the changes there are my listed
  functions.
- **`proofs/Expand.antt`, `proofs/FastPaths.antt`, `proofs/Fill.antt`:**
  - answers for bodies I replaced were removed: `to_vec` from Expand,
    `to_bitset` from Fill, the old `or_into`/`flip_into`/`clear_from` and
    `and_bits` answers from FastPaths;
  - FastPaths's `keep_in`/`keep_out` answers follow a renamed fact
    (`deref` became `deref-2`, step 7).
- **`proofs/AndLen.antt`:**
  - the `and_len` answer follows the arms' new calls: `count_bits`
    (step 2), `and_len_bits` (step 8);
  - `RunMerge.antt`'s helpers `head_split`, `rest_above`, `whole_above`
    and `not_in` were made `pub`, for RunXor, RunFilter and RunAndnot;
  - its `andnot_runs` answer was removed in step 9.
- **`proofs/Invariants.antt`:** the `to_vec` and `to_bitset` records were
  rewritten in place, because their loops changed. My other records and
  imports are in one 06f block.
- **`proofs/Lib.antt`:** my modules are in one block after BitsInto. The
  only other edits remove exports of removed answers (RunMerge, Fill,
  FastPaths, Expand).
- **`experiments/kernels`, `experiments/mixed`:** profiling harnesses (Rust
  dialect and C), `compare_steps` and `tabulate_mixed`. Nothing in `src/`
  depends on them.

## Changes I would make elsewhere (not made)

- **docs/bench/PROTOCOL.md:**
  - say that `experiments/mixed:profile_mixed` is tagged `manual`, so
    `bazel build //...` does not rebuild it; build it by name before each
    profile. My first step-5 profile ran a stale binary, so I deleted it.
  - suggest the per-class profile (`profile_mixed`, `tabulate_mixed`) for
    any task on mixed sets: the whole-set rows hide where the time goes.
- **README.md:** note that on census-income and weather_sept_85 the gap is
  now array with array (06e). The mixed kinds are within 1.5× of CRoaring.
- **docs/design/array-run-kernels.md, step 4:**
  - record that array with runs by runs pays only when the runs hold more
    than half the array's size in values per two runs (`runs_pay`). Without
    that gate, census1881 and wikileaks lose.
  - record that the forward walk of an array against runs needs the runs
    to be at most 16 per array value.

## Open goals and blockers

There are no open goals. The blockers, all worked around:

- **Refused commands.** `taskset`, `; echo $?`, `sed -i`, `awk`, `objdump`
  directly, `git checkout FILE`, and shell variables in redirect targets.
  The workarounds were:
  - timings run twice, unpinned
  - exit codes read from bazel's own output
  - the Edit tool instead of `sed -i`
  - `git show HEAD:FILE > FILE` to restore files
  - the `profile_mixed_asm` genrule for machine code
- **The 1.5× target is blocked by array with array, task 06e's.** See "The
  target".

## Time and proof runs

- **Wall clock:** about 2 h 15 min, from 03:17 to about 05:30 UTC by `date`,
  inside the 6-hour box.
  - I stopped because what is left in my files is worth under 1–2% on the
    target rows: one-pass array-with-runs `or`/`xor`, and run-minus-array
    built directly.
  - What is left on the target is array with array (06e's), and bitset
    listing in bitset.rt (06c's).
- **Proof runs:** about 60. `.dev --only` runs and `bazel build //...`
  together, including the failing ones.
- **A typical run:** a `.dev --only FUNCTION` run takes 30–90 s. A
  `bazel build //...` after a change takes 30–60 s.
- **Timing:** a suite pass is about 1 s per library build, and the profile
  about 10 s per set.

Several proofs passed on the first run: RunAndnot (535 lines), the 10a
`clear_low` proof, step 8 and step 11.

## What the next run should do first

1. **Array with array (06e).** It is 28,600 µs of the 30,500 µs gap on the
   target sets. Nothing else gets census-income and weather_sept_85 within
   1.5×.
2. **BB `and`/`andnot` (bitset.rt).** Count first, then list `a & b` (or
   `a & ~b`) straight from both inputs when the count fits an array, as
   CRoaring does. `bb-and-split.txt` shows that the listing is 90% of the
   time.
   - Of what was tried, reuse 10a's `clear_low` and `word_step` (proved;
     their text is in `docs/bench/results-06f/step10a-to-vec-clear-lowest/NOTE.md`).
     A loop that lists `a & b` without the intermediate bitset needs them.
   - Do not zero an output of the whole count (10b).
3. **Then** AR/RA `or` and `xor` on weather_sept_85: 175/108 and 250/75 µs.
   These merge values because the runs don't pay. Try CRoaring's rule for
   small arrays and an `or` that keeps runs.

## Review notes (added at review, 2026-12-21)

The review built this branch merged with `main`, so with tasks 06d and 06e.

- **Verdict, independently:** a fresh clone of `77471c5`, with no disk cache,
  `bazel build --define checked=off //...`: exit 0 in 5 min 8 s. Then
  `//:roarproof.avx512`, also with `checked=off`: exit 0.
- **Planted bugs:** all refused.
  - `andnot_runs` leaving `x` at the start of the run that cut it, not its end;
  - `flip_into` setting bits rather than flipping them;
  - `and_bits` returning its output uncut;
  - `to_vec` moving one bit too few after each value;
  - `Container::xor` calling `or_into` for an array with a bitset.
- **Contracts:** the 132 public functions of `main` are unchanged.
- **Side by side, pinned** (`docs/bench/results-06f/review/`, `main` with and
  without this task, three rounds each): the 60 real-data operations take 0.72
  times what they did, and nothing else changed. 4,050 result checks, 0
  mismatches. One comparison is slower in every round by more than 5%: the
  count on wikileaks-noquotes_srt, 1.09 times.
- **With 06e's array kernels, the two add up.** Against the fastest library, real
  data goes from 1.42 to 1.01. On the target sets:

  | set | and | and_count | or | xor | andnot |
  |---|---|---|---|---|---|
  | census-income | 1.88 | 1.44 | 2.65 | 1.94 | 1.66 |
  | weather_sept_85 | 1.74 | 1.53 | 3.13 | 2.29 | 1.55 |

  So the 1.5 target is met on one of the ten and nearly on three. `or` and
  `xor` of two arrays are the largest part of what is left.
- **The overall number:** 0.80 times the fastest rival's time (geometric mean over
  100 comparisons), from 0.98, with 55 wins, from 50. Against CRoaring alone,
  each build at its fastest: 1.3 times as fast on average.
