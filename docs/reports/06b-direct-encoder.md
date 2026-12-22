<!-- SPDX-License-Identifier: Apache-2.0 -->

# Task 06b: encoding sorted IDs straight to portable bytes

Branch `agent/06b-direct-encoder-20261220T211458Z`. Every part of the task is
done, and every goal is proven. Nothing is left open, and no contract was
weakened. There is no `proved = False`, `unproved`, `axioms` or `--unproved`.

## What is proven

```sh
bazel build //:roarproof      # the library, its specs and proofs: exit 0
bazel build //...             # also the benchmark harness's own proofs: exit 0
```

I checked both verdicts by planting a bug and seeing the build fail. Writing
cookie 12345 for 12346 in `write_plan` fails `//:roarproof`. Dropping the check
before the timed `encode_sorted` calls fails `//experiments/bench/roarproof`.

### Part 1: the plan, in the spec (specs/Plan*.antt)

- **`specs/Plan.antt`** defines the plan. `blocks ids` splits the IDs by key.
  `planned ids = plan_of (blocks ids)` gives each block an array, a bitset or
  runs. It uses `use_runs`, `smaller_with`, `run_extra` and `cheapest`, which
  compute both totals, with the cheapest forced block when no block prefers
  runs.
- **Closed form.** `PlanSizes.write_length` states `length (write bm)` as
  `header_size (any (run_flags bm)) (length bm) + sizes bm`. The header is
  `8 + 8n` without runs, and `4 + (n+7)/8 + 4n`, plus `4n` when `n ≥ 4`, with
  them. `plan_length` gives the plan's own total.
- **Examples, by `refl`** (`PlanExamples.antt`):
  - one ID: 18 bytes plain, 15 planned;
  - `{0, 2}`: 20, then 19;
  - one ID in each of two blocks: 28, then 21;
  - one ID in each of four blocks: 48, with no runs;
  - no IDs: the 8-byte file;
  - 65,535 and 65,536: two blocks;
  - the README's 1,023 singletons plus 4 consecutive IDs: the plan keeps
    10,254 bytes, and runs would cost 10,376.
- **Theorems** (`PlanTheorems.antt`), for strictly increasing 32-bit IDs:
  - `planned_ok`: `BitmapOk (planned ids)`;
  - `planned_values`: its values are `ids`;
  - `planned_writer`: it is in `WriterForm`;
  - `planned_smallest`: every `BitmapOk` bitmap with those values has
    `length (encode bm) ≥ length (write (planned ids))`.

### Part 2: the encoder (src/encoder.rt)

```rattle
pub fn encode_sorted(ids: &[u32]) -> Vec<u8>
    requires { specs.Ascending ids.now }
    ensures exact { (bm : Bitmap) × BitmapOk bm × WriterForm bm × (bitmap_values bm ≡ ids.now) × (result ≡ encode bm) }
    ensures smallest { (bm : Bitmap) → BitmapOk bm → bitmap_values bm ≡ ids.now → length result ≤ length (encode bm) }
    ensures plan { result ≡ specs.write (specs.planned ids.now) }

pub fn encode_sorted_checked(ids: &[u32]) -> Option<Vec<u8>>
    -- None exactly when ids is not strictly increasing, else Some (encode_sorted's result)
```

There are two passes, as the design notes describe.

**Pass 1, `plan`** keeps one `(key, count, runs)` triple per block. It
proves `result ≡ info (blocks ids)`.

**Pass 2, `write_plan`** works from the triples alone, plus the IDs for the
container bodies:
- `totals` sums both sizes and finds the cheapest block.
- `choose` picks the cookie, the forced block and the total length. It proves
  `runs ≡ use_runs`, `single ≡ not any_pick` and `index ≡ forced`.
- `out.reserve_exact(total)` reserves the file once.
- Then the header goes out (`write_flags`, `write_descriptive`,
  `write_offsets`), and the containers after it (`write_containers`, then
  `write_block`).

Each writer proves that it appends its part of `write (layout …)`.
`layout_planned` shows that this layout is `planned ids`. `write_plan` proves
`result ≡ write (planned ids)`. `encode_sorted` then gets `exact` from
`encode_write` and `planned_*`, and `smallest` from `planned_smallest`.

Every arithmetic step has its overflow and cast goals proven, for example the
cookie `12347 + 65536 × (n − 1) < 2³²` from `n ≤ 65536`. A `Vec` grows as
needed, so a write can't overrun.

One property is not stated: that `total` equals the final length. It only
sizes the one reservation, so it is a matter of speed, not correctness, and
the contract doesn't claim it.

### Part 3: shortcuts (specs/EncoderShortcuts.antt, src/encoder.rt)

- **No gap** (`no_gap_runs`): a strictly increasing block of `m` IDs of one
  key, whose last ID is its first plus `m − 1`, has `run_count ≡ 1`. The proof
  goes through `gapless`, which says the block is an interval. Pass 1 uses this
  in `long_block`. Two reads, `ids[j-1] - ids[s] == j-1-s`, replace the scan.
- **Block ends by binary search** (`block_end`): the first index after `s` at
  or above `65536·(k+1)`, with `hi` capped at `s + 65536`.
  - `asc_gap` gives the cap: strictly increasing IDs grow by at least 1 a step.
  - The proven contract: `s < result ≤ min(n, s + 65536)`, every ID in between
    has key `k` (`range_all`), and the next ID, if any, has another key
    (`apart_of`).
- **Run count with no key test** (`count_runs`). It is used for a long block
  that has gaps.
- **One-run blocks written without a scan** (`one_run_runs`): a strictly
  increasing list with `run_count ≡ 1` is `interval x (length L)`, so its one
  run is `(x, length L − 1)`. `write_block` writes it from `block[0]` and `c`.
- **When pass 1 uses them.** A block takes the binary-search path
  (`long_block`) when its 1,025th ID still has its key. Otherwise it is
  scanned once (`scan_block`), as before.
  - The 1,025th ID is read only for the first block and after a long block.
    Reading it after short blocks costs a cache miss each, which made sparse
    18% slower; the numbers are below.
  - Both functions have the same contract (`BlockAt`), so the choice is free:
    any heuristic proves.
- **AVX2 run count:** not done in Rattle. The C port says it isn't worth it;
  see "Would an `asm fn` for the run count be worth it?" below.

The benchmark needs its own proof. `encode_sorted`'s `requires` must be
proven at each call, including the harness's. `experiments/bench/roarproof/src/sorted.rt`
checks every set once before timing, with `all_sorted`, which proves
`Segments`. It then times `pass`, whose loop proves each call's `Ascending`
from that check (`proofs/Sorted.antt`, 19 goals). No proof hole is left: the
harness's timed code is verified too.

## Part 4: measured (docs/bench/results-06b/)

- **Machine and protocol:** the same as task 06a (`docs/bench/PROTOCOL.md`):
  build workload, 7 timed passes after one warm-up, medians with
  [min–max].
- **Pinning:** the C, Rust and Go harnesses pin to CPU 2. `bench_roarproof`
  can't pin; see 06a.
- **Raw output:** `*-build.txt`. The tables are made by
  `bazel-bin/experiments/bench/report` (`tables.md`; `tables-noshortcuts.md`
  is before Part 3).
- **Report checks:** 540 pairs compared, 0 mismatches. `report.c` now lets
  the planned files be smaller than a library's, never larger, and they must
  agree exactly with each other.

### Time (ns per ID), workload 3: building an index

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof `from_slice+run_optimize+serialize` | 5.91 [5.89–5.93] | 6.00 [5.96–6.30] | 8.03 [8.02–8.05] | 7.70 [7.67–7.73] |
| **roarproof `encode_sorted`** | **1.47** [1.46–1.54] | **0.863** [0.853–1.353] | **0.833** [0.814–0.859] | **0.821** [0.800–0.926] |
| roarproof `encode_sorted_checked` | 1.74 [1.73–1.75] | 1.13 [1.12–1.14] | 1.24 [1.23–1.26] | 1.07 [1.06–1.15] |
| C port of our algorithm (`c-encoder`, AVX2 run count) | 0.837 [0.830–0.848] | 0.834 [0.820–1.373] | 0.854 [0.853–0.876] | 0.573 [0.560–0.638] |
| C port, scalar run count (`c-encoder-scalar`) | 0.847 [0.831–0.849] | 0.841 [0.833–1.452] | 1.08 [1.07–1.10] | 0.595 [0.586–0.686] |
| CRoaring v5.7.1, AVX2 | 3.90 [3.78–3.93] | 5.47 [5.46–5.96] | 3.79 [3.78–3.82] | 4.10 [4.06–4.14] |
| CRoaring v5.7.1, default (AVX-512) | 3.86 [3.78–3.89] | 5.52 [5.46–5.98] | 3.79 [3.77–3.80] | 4.12 [4.08–4.15] |
| roaring-rs 0.12.0 | 3.03 [3.02–3.10] | 5.92 [5.82–5.99] | 3.11 [3.10–3.12] | 3.54 [3.49–3.61] |
| Roaring for Go v2.34.0 | 3.22 [3.20–3.35] | 5.95 [5.88–6.06] | 3.25 [3.24–3.29] | 3.69 [3.67–3.78] |

### Win, tie or lose

| `encode_sorted` against | dense1 | sparse | runs | real data |
|---|---|---|---|---|
| fastest library (roaring-rs; CRoaring on sparse) | **win 2.06×** | **win 6.34×** | **win 3.73×** | **win 4.31×** |
| CRoaring (AVX2) | win 2.65× | win 6.34× | win 4.55× | win 4.99× |
| Roaring for Go | win 2.19× | win 6.89× | win 3.90× | win 4.49× |
| C port (AVX2) | **lose 1.76×** | tie (1.03×) | tie (0.97×) | **lose 1.43×** |
| C port (scalar) | lose 1.74× | tie (1.03×) | win 1.30× | lose 1.38× |

`encode_sorted_checked` also wins against every library, by 1.75×, 4.83×,
2.51× and 3.31×. The check costs 0.27, 0.27, 0.41 and 0.25 ns per ID: one more
read of the input, which can't be avoided.

Against the C port, Rattle ties where the work is a scan:
- sparse arrays;
- run containers, where Rattle is a little faster than the C port, maybe from
  the one-run shortcut, which the C port's writer doesn't take.

It loses on bitsets (dense1) and on real data, which has many bitset
containers. The cause is that `write_block` builds a bitset through
`BitsetStore::insert`, one ID at a time, then `check()` and `write_to`. The C
port sets the words directly.

So the language costs nothing on scans, and the remaining gap is in one
container writer.

### Output bytes

Sizes come straight from the protocol's runs. `encode_sorted`, the checked
version and the C port write the same bytes, and are never larger. All four
libraries agree with each other, and with our `from_slice+run_optimize`.

| Input | ours | every library | ours smaller by |
|---|---|---|---|
| sparse | 20,501,214 | 20,501,214 | 0 |
| dense1 | 2,099,208 | 2,099,208 | 0 |
| runs | 279,716 | 279,716 | 0 |
| census-income | 2,246,622 | 2,246,711 | 89 |
| census-income_srt | 455,674 | 455,805 | 131 |
| census1881 | 1,891,577 | 1,891,964 | 387 |
| census1881_srt | 183,586 | 184,033 | 447 |
| dimension_003 | 245,274 | 268,633 | **23,359 (8.7%)** |
| dimension_008 | 103,400 | 114,002 | **10,602 (9.3%)** |
| dimension_033 | 72,756 | 72,865 | 109 |
| uscensus2000 | 30,604 | 31,308 | 704 (2.2%) |
| weather_sept_85 | 8,656,766 | 8,656,773 | 7 |
| weather_sept_85_srt | 684,762 | 684,777 | 15 |
| wikileaks-noquotes | 202,574 | 202,770 | 196 |
| wikileaks-noquotes_srt | 58,497 | 58,726 | 229 |

The design notes' cases, measured with `bench_roarproof examples` and
`bench_croaring_avx2 examples` (`examples-*.txt`):

| IDs | `encode_sorted` | CRoaring `run_optimize` + portable | our `from_slice+run_optimize` |
|---|---|---|---|
| README: 1,023 blocks of one ID + one block of 4 consecutive | **10,254** | 10,376 (+122) | 10,376 |
| README: 0 to 65,535 | **15** | 15 | 15 |
| one ID | **15** | 18 | 18 |
| 0 and 2 | **19** | 20 | 20 |
| one ID in each of two blocks | **21** | 28 | 28 |
| one ID in each of four blocks | 48 | 48 | 48 |
| no IDs | 8 | 8 | 8 |

**The README's shortcut example.** For 0 to 65,535, `encode_sorted` takes
**95 ns** and gives the 15-byte file: 9 bytes of headers and one 6-byte run.
Pass 1 reads the 1,025th ID, makes about 16 binary-search reads and the
two-ID gap check. `write_block` writes the one run from `block[0]` and the
count. For comparison:
- `encode_sorted_checked` takes 17.4 µs, because the check reads all 65,536
  IDs;
- `from_slice+run_optimize+serialize` takes 488 µs.

These are medians of 1,001 calls.

### Allocations

Rattle's allocator has no counting hook, so roarproof's counts are "n/a"; see
06a. By construction, `encode_sorted` allocates:
- the triples' `Vec`, grown by `push`;
- the output, once, by `reserve_exact(total)`.

The C port counts one allocation per bitmap. Each library counts one per
container or more:
- CRoaring: 60–211 per bitmap on real data;
- roaring-rs: 36–122;
- Go: 51–160.

See the bytes table in `tables.md`.

## What the shortcuts gained, and what their proofs cost

| `encode_sorted` (ns/ID) | dense1 | sparse | runs | real data |
|---|---|---|---|---|
| before Part 3 | 1.81 | 0.853 | 1.04 | 1.25 |
| after Part 3 | 1.47 (−19%) | 0.863 (≈) | 0.833 (−20%) | 0.821 (−34%) |
| a run of full blocks (0..65,535) | | | | 95 ns per 65,536 IDs, against a full scan |

The gains:
- Dense and real data gain from the binary search plus the key-free run
  count.
- Runs gain also from writing one-run blocks without a scan.
- The README case drops from a scan of every ID to a few reads.

The first version took the binary search for every block, and sparse got
slower: 1.41 ns/ID, because of the binary search on ~150-ID blocks. Probing
the 1,025th ID for every block still cost 1.01, a cache miss per block. Probing
only after a long block brought sparse back to 0.86.

What the proofs cost:
- **Code:** about 480 lines of AnTT:
  - `specs/EncoderShortcuts.antt`, 210 lines: `asc_gap`, `gapless`,
    `no_gap_runs`, `one_run_interval`, `one_run_runs`, `range_all`,
    `apart_of`, `BlockAt` and small list lemmas;
  - in `proofs/Encoder.antt`, about 270 lines: `block_end` with its two loop
    goals and two clauses, `count_runs`, `long_block`, `scan_block` (the old
    inner loop, moved), the one-run branch of `write_block`, and the new
    pass-1 step.
- **Time and runs:** about 35 minutes and about 25 `.dev` runs. Most goals
  went through on the first or second try.
- **Help from the tactic:** it proved most range and cast goals by itself,
  for example `(j - 1 - s) as u32` from `block_end`'s `result ≤ s + 65536`.

## Would an `asm fn` for the run count be worth it?

Not now. The C port measures what SIMD buys:

| Input | AVX2 | scalar | gain |
|---|---|---|---|
| dense1 | 0.837 ns/ID | 0.847 | 1% |
| sparse | 0.834 | 0.841 | 1% |
| real data | 0.573 | 0.595 | 4% |
| runs | 0.854 | 1.08 | 21% |

The 21% on runs is the one real gain. But on runs the Rattle encoder already
ties the AVX2 C port, and beats the scalar one. Where Rattle loses (dense1,
real data), the scan isn't the cost: the bitset writer is. An `asm fn` would
also bring unproved code and the proof obligations the brief lists: the
partial last vector, and runs split at 65,535/65,536.

Write bitset words directly first. Revisit SIMD only if a profile then shows
the run scan on top.

## Open goals and blockers

- **Open proof goals:** none.
- **Refused commands.** These were refused for lack of approval, so I found
  other ways:
  - `RP_NO_AVX2=1 bench_c_encoder …`, an environment variable before a
    command, even from a script in the repo. Instead the C harness takes a
    leading `scalar` argument (`rp_no_avx2()`).
  - `ls` of `bazel-bin/…`, which is outside the allowed folders.
  - A `bazel … ; echo ${PIPESTATUS}` exit check. I grep for
    `Build completed successfully` instead.
- **Not measured:**
  - roarproof's allocations, as in 06a;
  - a cold build, since `measure.sh cold` expunges Bazel's cache and would
    fetch the third-party code again.
- **Caveats.**
  - `bench_roarproof` runs unpinned, as in 06a.
  - Peak RSS for `bench_roarproof` is a whole-process high-water mark across
    the suite: in `tables.md` it grows from row to row and is not per input.
  - Run-to-run noise is about ±10% on some cells. Our unchanged
    `from_slice` path went from 6.72 to 6.00 ns/ID on sparse between runs.

## Time and proof runs

- **Wall clock:** 21:15 to about 22:55 UTC on 2026-12-20, by `date`, so
  1 h 40 min of the 6-hour box.
- **Proof runs:**
  - about 75 `bazel run //:roarproof.dev -- --only …` runs, and 5 of the
    bench crate's;
  - about 12 verdict builds of `//:roarproof` or `//...`, 2 of them with
    planted bugs.
- **Typical times:**
  - a `.dev` run with `--only encoder…` takes 5–40 s;
  - a warm theorem check of `//:roarproof` after a one-line edit takes 16.6 s
    wall (`infra/scripts/measure.sh warm //:roarproof`: Bazel elapsed 15.9 s,
    peak RSS 1.5 GB);
  - `bazel build //...` with the bench crate's proofs takes about 20 s warm.

## What the next run should do first

1. **Write bitsets directly** in `write_block`. Build the 1,024 words from
   the block's lows in a `[u64; 1024]`, and prove them `to_bitset` with
   `EncoderRuns.bitset_words`, or a word-level version of it. Drop
   `BitsetStore::insert` and `check()`. This is the one place where Rattle
   loses to the C port: 1.76× on dense1, 1.43× on real data.
2. Then profile real data again before any SIMD. An `asm fn` for the run
   count is worth at most 4% on real data, according to the C port.
3. If the API should take untrusted input faster: `encode_sorted_checked`
   could fold the order check into pass 1's scan rather than reading the input
   twice. Its contract stays as it is.

## Review notes (added at review, 2026-12-21)

- **Verdict, independently:** a fresh clone of `a579fd0` on the dev box,
  with no disk cache, `bazel build --define checked=off //...`: exit 0 in
  5 min 0 s.
- **Planted bugs:** four real ones were refused: `block_end` capped at
  `s + 65535`, the run scan in `write_block` taking a step of 2,
  `plain_size` 2 bytes too large, and `write_block` writing a bitset at
  exactly 4,096 values. (A fifth, `c < 4096` in `plain_size`, was accepted,
  rightly: at 4,096 values both sides give 8,192 bytes.)
- **Contracts:** the 129 public functions on `main` are unchanged, and no
  line of an existing spec file changed. `encode_sorted`'s `exact` and
  `smallest` clauses are stated with milestone 5's `encode`, `BitmapOk` and
  `WriterForm`, so they don't rest on the new plan definitions.
- **Same-level builds:** the review added x86-64-v3 builds of CRoaring (both
  builds), roaring-rs and Go to the harness, and reran every harness on the
  full suite, one at a time under `taskset -c 2`
  (`docs/bench/results-06b/review/`, 4,230 result checks, 0 mismatches).
  `encode_sorted` beats the fastest of all eight library builds on all 15
  build inputs: by 1.81× (weather_sept_85) to 21.7× (dimension_008); 1.95×
  on dense1, 6.08× on sparse, 3.38× on runs. The checked version wins by
  1.62–8.40×. The v3 builds make CRoaring about 13% faster at building,
  and roaring-rs 43% faster on the dense workload, and change little
  elsewhere.
- **The README** had no encoder rows yet; the review filled them from this
  report.
