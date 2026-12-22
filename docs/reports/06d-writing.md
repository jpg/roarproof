<!-- SPDX-License-Identifier: Apache-2.0 -->

# 06d: writing in blocks

## Summary

- **Writing (`serialize`)** copies container bodies in 64-byte vector blocks.
  - Geomean against the fastest library build: **3.62× → 1.23×** (1.225 and
    1.234 on the two final runs).
  - Every input is faster than before. dense1 is 13.4× → 1.03–1.11×, sparse
    3.5× → 1.11–1.16×, and the 12 real sets together 4.8× → 1.10×.
  - Run-heavy input is still **1.9×** the fastest library. See "Open goals".
- **`encode_sorted`** builds a bitset block's words directly, a word at a time
  with no branch, and writes them as blocks.
  - Geomean against the C port: **1.127 → 0.968 / 0.973**.
  - dense1 is 1.71× → 0.90×, so it is now 10% faster than the C port. On the
    12 real sets together it takes 0.577 ns per ID against the C port's 0.624.
  - Sparse (0.93) and runs (0.77–0.80) did not lose.
- **No contract on an existing public function or type changed.** No
  `unproved`, `proved = False`, `axioms` or `--unproved`.
- `bazel build //...` exits 0 at every commit. I checked it before each one,
  and again after the last revert.

**What is proven.** This command checks the whole library and the harness,
and exits 0 ("Build completed successfully"):

```
bazel build //...
```

The proofs cover:

- `serial::put_words` appends `all_le_bytes 8` of the words.
- `serial::put_values` and `gather_values` append `all_le_bytes 2` of the
  values.
- `serial::put_pairs` and `gather_pairs` append `runs_bytes` of the pairs.
- The new `put_u32` appends `le_bytes 4` (it uses `u32::to_le_bytes`).
- `ArrayStore`, `BitsetStore` and `RunStore::write_to` call these, and their
  contracts are unchanged.
- `encoder::block_words` returns exactly `to_bitset (low_parts block)`.
- `write_block` (contract unchanged) writes those words with `put_words`.

## What I did, step by step

All times are from unpinned runs, each made twice (see "Setup"). Ratios are
our median against the fastest library build on each input, from
`report --ratios`.

- **Write libraries:** croaring-avx2/-default, roaring-rs and go, each plain
  and -v3, from `before-*-write.txt`.
- **Build:** the c-encoder (the C port of the plan), croaring-avx2-v3 and
  roaring-rs-v3, from `before-*-build.txt`.
- **Proof size** is the lines added and removed under `proofs/` and `specs/`
  in that commit.

### Part 1: profile (f33ee79, `profile-write-before.txt`)

`bench_roarproof profile DIR 7` times three things on their own: the
`serialized_size` pass, `serialize`, and each container kind's `write_to`.

The largest costs, before any change, were the container bodies, pushed one
byte at a time:

| Kind | Cost before |
|---|---|
| Bitset | ~0.85 ns/B |
| Run | ~0.6 ns/B |
| Array | ~0.36 ns/B |

Headers (descriptive, offsets, flags) mattered only for sets of many small
bitmaps. On dimension_003, dimension_008 and uscensus2000 they were 55–60%
of the time. `encode_sorted` lost to the C port mostly in its bitset blocks.
Its stores cost ~1.2 ns per ID, and dense1 is 8.4 M IDs.

### Part 2: block writes in `serialize`

| Step (commit) | Change | Write geomean | Notable inputs | Proof size |
|---|---|---|---|---|
| baseline (1de4146) | pushes | 3.616 | dense1 13.4×, runs 8.1×, sparse 3.5× | — |
| 1 (fdb3111) | bitset words, eight at a time: `Simd<u64,8>::to_le_bytes`, `extend_from_bytes` | 2.69 | dense1 1811 → 218 µs | +155 / −32 |
| 2 (521c1bc) | arrays 32 values at a time (`Simd<u16,32>`); runs 16 pairs in 32 lanes | 1.375 | sparse 1.21, runs 2.17 | +228 / −80 |
| 3 (3f3fbd3) | bitset: grow by 8,192 zeros, store each 64-byte block in place (`copy_to_slice_unchecked`) | 1.329 | dense1 145 µs (1.08×) | +102 / −34 |
| 4 (f87ce0b) | runs: one u32 lane `s + 65536·l` a pair, 16 to a block, the rest one partial block | 1.312 / 1.331 | runs 2.01 / 2.16 | +132 / −83 |
| 5 (84be274) | `put_u16`/`put_u32` as one extend of `to_le_bytes`; array tail one partial block | 1.274 / 1.270 | dimension_003 0.85, sparse 1.14 / 1.08, but uscensus2000 1.64 | +80 / −26 |
| 6 (bf250c6) | array tail under 8 values one by one, longer as a partial block | 1.218 / 1.245 | uscensus2000 1.25 / 1.18 | +46 / −24 |
| final (88ddd2b) | `put_u16` back to two pushes, for the encoder (Part 3) | 1.234 / 1.225 | see below | (in Part 3) |

Choices behind these steps came from the unproved `copybench` harness mode
(`bench_roarproof copybench 11`):

- **Bitset in place:** 139 µs, against 216 µs for one extend per vector.
- **Runs as u32 lanes:** 15.7 µs, against 86 µs for the 32-lane `u16` gather.
- **Arrays:** in place was slower (2.75–3.0 ms against 2.05 ms).

Final write, output GB/s (`part3-u16push-roarproof-write-1.txt` against the
library files):

| Implementation | dense1 | sparse | runs | real data (12 sets) |
|---|---|---|---|---|
| roarproof before | 1.16 | 2.62 | 1.52 | 1.61 |
| **roarproof now** | **14.0** (run 2: 14.6) | **7.97** (8.32) | **6.47** (6.55) | **7.06** (7.17) |
| croaring-avx2 | 15.3 | 8.17 | 11.5 | 7.74 |
| croaring-default | 15.5 | 8.10 | 11.6 | 7.37 |
| roaring-rs | 15.0 | 9.26 | 2.43 | 6.11 |
| go | 3.51 | 1.98 | 1.38 | 2.58 |
| croaring-avx2-v3 | 15.4 | 8.22 | 12.3 | 7.70 |
| croaring-default-v3 | 15.6 | 8.07 | 10.8 | 7.51 |
| roaring-rs-v3 | 15.1 | 8.97 | 2.79 | 6.15 |
| go-v3 | 3.49 | 2.18 | 1.32 | 2.57 |
| memcpy | 16.8 | 16.5 | 51.3 | 13.9 |

Per-input ratios against the fastest library (final, run 1 / run 2):

| Input | Ratio |
|---|---|
| sparse | 1.16 / 1.11 |
| dense1 | 1.11 / 1.07 |
| runs | 1.91 / 1.89 |
| census-income | 1.18 / 1.13 |
| census-income_srt | 2.07 / 2.13 |
| census1881 | 1.27 / 1.22 |
| census1881_srt | 1.24 / 1.19 |
| dimension_003 | 0.85 / 0.83 |
| dimension_008 | 0.83 / 0.78 |
| dimension_033 | 0.99 / 1.12 |
| uscensus2000 | 1.18 / 1.18 |
| weather_sept_85 | 1.29 / 1.22 |
| weather_sept_85_srt | 1.56 / 1.67 |
| wikileaks-noquotes | 1.37 / 1.54 |
| wikileaks-noquotes_srt | 1.10 / 1.29 |

The run 2 per-input numbers are those of step 6, which has the same container
code. The final run 2 geomean is 1.225.

### Part 3: `write_block` builds the bitset's words directly

I timed both ways to build the words, and a third, in the harness's
`wordbench` mode. That mode is unproved code in the harness, run on every
encoder block of more than 4,096 IDs, and times each half on its own
(`part3-wordbench-{1,2}.txt`). Times are in ms per pass over all such blocks
of the input:

| Input | the store (before) | per ID `words[k] \|= bit` | per word, branch on new word | **per word, no branch** | writing them (`put_words`) |
|---|---|---|---|---|---|
| dense1 | 10.58 | 9.63 | 9.49 | **4.66** | 0.144 |
| census-income | 8.72 | 7.94 | 7.04 | **3.62** | 0.101 |
| census-income_srt | 8.33 | 7.80 | 4.86 | **3.17** | 0.105 |
| weather_sept_85 | 14.01 | 12.46 | 14.09 | **6.22** | 0.425 |
| weather_sept_85_srt | 22.50 | 20.94 | 13.17 | **8.80** | 0.502 |
| dimension_003 | 3.07 | 2.79 | 1.69 | **1.15** | 0.091 |

- **Per ID** waits on the store-to-load of the same word for consecutive IDs.
- **Per word with a branch** mispredicts on random data, so it is slower than
  the store on weather_sept_85.
- **The kept one** has no branch: `acc = keep_if(k == cur, acc) | bit(low % 64);
  cur = k; words[k] = acc`. It stores the word so far at every ID, so no word
  is read back and nothing waits on a branch.
- **Writing is 1–3%** of a block's cost in every case.

The proof (`proofs/BlockWords.antt`, lemmas in `specs/Lemmas/BlockWords.antt`)
keeps an invariant with five facts:

1. the words so far hold the first `t` low parts;
2. `words[cur] = acc`;
3. every word after `cur` is 0;
4. the next ID's word is `cur` or later;
5. there are 1,024 words.

Each step is `insert_bit` (specs/Lemmas/Bits.antt), applied to word `cur` or
to a zero word. At the end, `words_unique` gives `to_bitset`.

At first this regressed the array-heavy inputs (sparse 0.93 → 1.81× the C
port). The encoder writes arrays with `put_u16` per value, and step 5 had made
`put_u16` one 2-byte extend. With `put_u16` back to two pushes, every encoder
input is at or under its baseline, and writing is unchanged (1.23).

Build, ns per ID (`part3-u16push-roarproof-build-1.txt`; run 2 in brackets):

| Implementation | dense1 | sparse | runs | real data (12 sets) |
|---|---|---|---|---|
| roarproof `encode_sorted` before | 1.44 | 0.858 | 0.925 | 0.869 |
| **roarproof `encode_sorted` now** | **0.759** (0.755) | **0.857** (0.855) | **0.830** (0.865) | **0.577** (0.575) |
| roarproof `encode_sorted_checked` now | 1.03 | 1.12 | 1.28 | 0.834 |
| roarproof from_slice + run_optimize + serialize | 5.72 | 5.39 | 8.05 | 7.54 |
| c-encoder (C port) | 0.843 | 0.919 | 1.08 | 0.624 |
| croaring-avx2-v3 | 2.93 | 5.52 | 3.05 | 3.43 |
| roaring-rs-v3 | 3.14 | 4.88 | 3.23 | 3.51 |

Per input against the C port (before → now, run 1 / run 2):

| Input | Before | Now |
|---|---|---|
| sparse | 0.933 | 0.933 / 0.930 |
| dense1 | 1.712 | 0.899 / 0.895 |
| runs | 0.857 | 0.768 / 0.801 |
| census-income | 1.607 | 0.834 / 0.843 |
| census-income_srt | 0.871 | 0.863 / 0.864 |
| census1881 | 1.120 | 1.124 / 1.111 |
| census1881_srt | 1.002 | 0.980 / 0.951 |
| dimension_003 | 2.053 | 2.038 / 2.124 |
| dimension_008 | 2.002 | 1.909 / 1.926 |
| dimension_033 | 1.033 | 1.045 / 1.039 |
| uscensus2000 | 0.533 | 0.461 / 0.493 |
| weather_sept_85 | 1.853 | 0.927 / 0.917 |
| weather_sept_85_srt | 0.825 | 0.819 / 0.813 |
| wikileaks-noquotes | 1.130 | 1.180 / 1.134 |
| wikileaks-noquotes_srt | 0.719 | 0.721 / 0.730 |
| **geomean** | **1.127** | **0.968 / 0.973** |

Proof size for Part 3 (88ddd2b): +169 / −27. That includes the `put_u16`
revert in proofs/Serial.antt. The harness's `wordbench` needed one proof of
its own (`experiments/bench/roarproof/proofs/Words.antt`, 12 lines): the
`put_words` length.

### Part 4: dropped, both slower (ab8de95)

Neither change was faster, so I dropped both. Their timings are kept in
`docs/bench/results-06d/part4-*`.

- **One allocation for the plan's Vec.** I tried
  `reserve_exact(min(n, last_key + 1))`, and it proved with no new proof. The
  geomean against the C port was 0.971 and 0.994, against 0.968 and 0.973
  without it. dimension_003 did not move (2.03–2.06). The per-bitmap cost of
  the dimension sets is not the plan's growth.
- **`write_block`'s arrays 32 values at a time.** I tried `gather_lows` into a
  `[u16; 32]`, `to_le_bytes`, then one extend. It was fully proved, but slower:
  - sparse went 0.93 → 1.15×, census1881 1.11 → 1.69× and
    census-income_srt 0.86 → 1.21×;
  - runs lost too (0.80 → 0.92×), although it has no arrays. That suggests
    the extra function changed how `write_block` was inlined.

  The patch is kept as `docs/bench/results-06d/part4-arrays-dropped.patch`.
- **Not tried:** the same block write for `write_block`'s runs. The array
  result says the encoder's per-value loops are already near what the C port
  does, and the run-heavy inputs were already 0.77–0.80× the C port.

## Also dropped

- `#[inline]` on the gather helpers and `put_u16`/`put_u32`: no change in the
  profile (run `write_to` 25.8 µs either way). Reverted.
- `put_u16` as one extend (step 5): it helped write headers a little, but cost
  the encoder up to 2.4× on array-heavy inputs (see Part 3). Reverted to two
  pushes. `put_u32` stays one extend.

## Does writing now match the libraries?

| Input | Target | Result | Met? |
|---|---|---|---|
| Bitset-heavy (dense1), write | within 10% | 1.03–1.11× over the four dense1 measurements of the final code | borderline |
| Run-heavy (runs), write | within 10% | 1.9× | no |
| census-income_srt, write | — | ~2.1× | no |
| weather_sept_85_srt, write | — | 1.6× | no |
| Real data (12 sets) together, write | — | 1.10× (run 2: 7.17 against 7.74 GB/s, 1.08×) | — |
| Every input, write | no slower than before | all faster | yes |
| dense1, `encode_sorted` | within 10% of the C port | 0.90× (faster) | yes |
| Real data together, `encode_sorted` | within 10% of the C port | faster | yes |
| Real data per set, `encode_sorted` | within 10% of the C port | all within 10% except dimension_003 (2.04–2.12×), dimension_008 (1.91–1.93×), census1881 (1.11–1.12×) and wikileaks-noquotes (1.13–1.18×) | partly |
| Sparse and runs, `encode_sorted` | no loss | no loss | yes |

## Open goals and blockers

There are no open proof goals. Every goal of the kept code is proved, and
`bazel build //...` passes. These targets are not met:

- **Run-heavy write (runs 1.9×, census-income_srt 2.1×, weather_sept_85_srt
  1.6×).** On runs (44 µs, `profile-write` with `len_ns`):
  - **`RunStore::len` takes 13.7 µs.** It is the per-container cardinality
    that the descriptive header asks for, and it is already ~0.6 cycles a
    run.
  - **The run bodies take 25 µs.** That is 10 µs more than the same copy in
    `copybench`: per-container calls, the count, and the partial tail
    block.
  - **CRoaring needs 22.7 µs in all.** Its run containers are already the
    format's bytes in memory, so it copies them with memcpy.

  Getting closer needs one of two changes outside this task's files: a
  cardinality kept in `RunStore`, or a proven view of `&[(u16, u16)]` as its
  little-endian bytes. Neither is in this task's file list.
- **Encoder on many small bitmaps (dimension_003/008 ~2× the C port, the same
  as before).** It is not the plan's allocation (Part 4). The next suspects
  are the output's allocation, the `choose`/`totals` pass and the header
  writers. A per-pass profile of `encode_sorted` would tell which.
- **Unpinned timings.** `taskset` was refused (see "Setup"), so medians move by
  about 5–10% between the two runs.

No error text: nothing is blocked by an error.

## Files touched outside the list

- `proofs/Serial.antt`: removed the old `write_to` loop proofs of the three
  stores, whose bodies changed. The `put_u16` and `put_u32` proofs were
  rewritten for their bodies, and `put_u16` ended back at its original
  proof.
- `proofs/Encoder.antt`: the `write_block` proofs for the new bitset branch.
  These are the encoder's own proofs.
- **Shared lists:** proofs/Lib.antt, proofs/Invariants.antt and
  specs/Lemmas.antt. My lines are in one `Task 06d` block each, plus removals
  of the replaced loops' names.
- `experiments/bench/c/report.c`: the `--ratios WORKLOAD OURS FILE...` mode.
  For build, OURS is `roarproof-encode_sorted`.
- `experiments/bench/roarproof/src/main.rs`: the `profile` (now with `len_ns`),
  `copybench` and `wordbench` modes.
- `experiments/bench/roarproof/proofs/Words.antt` (new) and
  `experiments/bench/roarproof/proofs/Lib.antt`: the harness's `put_words`
  requires.
- **Nothing else in `src/` changed.** The changes are in `serial.rt`,
  `encoder.rt` and the three `write_to` bodies.
- **New lemma files:** specs/Lemmas/Blocks.antt and
  specs/Lemmas/BlockWords.antt. Blocks.antt still holds `pairs_step` and
  `runs_append`, from the 32-lane run version. They are proved, but nothing
  uses them now, and the next run may delete them.

## Proposed changes to README.md and docs/bench/PROTOCOL.md (not made)

- **PROTOCOL, "Writing an existing bitmap":** say that the harness frees each
  output after the timed pass. Fresh pages are not what costs: `reused_ns`
  matched `write_to_ns` in every profile.
- **PROTOCOL:** document `report --ratios WORKLOAD OURS FILE...`. Name
  `roarproof-encode_sorted` as the implementation for build comparisons
  against the c-encoder.
- **PROTOCOL:** when `taskset` is refused, run each timing twice, unpinned,
  and report both. That is what this run did.

## Setup, time and proof runs

- **Machine and pinning:** this box, unpinned. `taskset` was refused (as in
  06d's baseline commit 1de4146), so every timed step ran twice. Nothing else
  ran during a timed pass.
- **Results:** docs/bench/results-06d/, committed after each timed step.
- **Wall-clock:** about 1 h 05 min by `date`, from 02:57 to about 04:02 UTC on
  2026-12-21.
- **Proof runs:** about 43 `roarproof.dev` trials (`--only` a prefix), and
  about 17 verdict builds of `bazel build //...`. On top of those, about 5
  harness-only builds of `//experiments/bench/roarproof:bench_roarproof`.
- **Typical times:** a warm verdict build took 14–18 s. A `.dev` trial of one
  module took 10–40 s.

## What the next run should do first

1. **Profile `encode_sorted` on dimension_003 by pass.** Time `plan`,
   `choose`, the headers and `write_containers` (they are private, so through
   a harness mode or a temporary pub). That decides where its 2× against the
   C port on many small bitmaps goes.
2. **Run-heavy write.** Decide, with the owner of `src/run.rt`, whether
   `RunStore` may keep its cardinality. Then the descriptive header costs
   nothing per run, which is ~30% of the runs input.
3. **Find out why the 32-value array block was slower inside `write_block`.**
   Prototype it in the harness first (as `wordbench` did) before proving it
   again.

## Review notes (added at review, 2026-12-21)

The review built this branch merged with `main`, so with task 06c.

- **Verdict, independently:** a fresh clone of `7f9bc46`, with no disk cache,
  `bazel build --define checked=off //...`: exit 0 in 5 min 8 s. Then
  `//:roarproof.avx512`, also with `checked=off`: exit 0.
- **Planted bugs:** all refused.
  - `put_words` storing each block eight bytes late, so past the end;
  - `put_words` stopping before the last block;
  - `put_values` dropping the last value of a tail;
  - `gather_pairs` with a run's start and length swapped;
  - `block_words` carrying the last word's bits into the next.
- **Unchecked loads and stores.** `src/` now has `unsafe` calls
  (`from_slice_unchecked`, `copy_to_slice_unchecked`). In Rattle each still has
  a `requires` on the slice's length, and the verdict includes its proof; the
  first two planted bugs test exactly that.
- **Contracts:** the 132 public functions of `main` are unchanged. There are
  three new ones, `put_words`, `put_values` and `put_pairs`.
- **Side by side, pinned** (`docs/bench/results-06d/review/`, `main` with 06c
  against the same with 06d, three rounds each): writing takes 0.35 times what
  it did, building 0.83, and the dense and real-data operations are unchanged.
  4,050 result checks, 0 mismatches.
- **Against the fastest library,** pinned: writing 1.29 (this report: 1.23,
  unpinned). `encode_sorted` against the C port: 1.00 (this report: 0.97), so
  level rather than faster.
- **The encoder's sensitivity to its neighbours** (task 06c's review saw three
  sets 20-36% slower): not seen here. No build input is more than 5% slower
  than before in every round.
- **The overall number:** 1.01 times the fastest rival's time, from 1.22, with 46
  wins of 100.
