<!-- SPDX-License-Identifier: Apache-2.0 -->

# Task 06a: benchmarks and cross-reading tests

Run of 2026-12-20, 12:44 to 16:10 UTC, on branch
`agent/06a-benchmarks-20261220T124443Z`.

## Summary

- **Four libraries, built by Bazel and pinned by hash:** CRoaring v5.7.1
  (built twice, with its defaults and with AVX-512 off), roaring-rs 0.12.0,
  Roaring for Go v2.34.0, and roarproof as a `rattle_binary` with `o3 = True`.
  The harnesses are under `experiments/bench/`. Every third-party target is
  `manual`, so `bazel build //...` needs no network.
- **Cross-reading: no mismatch.** Two seeds, 30,000 scripts, 120,000 results,
  every writer × reader cell over the four libraries. The two official test
  files round-trip byte for byte in all four.
- **Part 3b:** `RoaringBitmap::and_len` is in, with the contract the task
  gives, it allocates nothing, and it is proved.
- **Part 4:** five rounds of replacements (over 30 functions in all), all
  proved, with no contract changed. Our time against the fastest library
  went:
  - successive operations on real data: from 1.35–8,566× slower to
    1.00–6.2×. We are now the fastest in 23 of the 60 cells (12 sets × 5
    operations);
  - building an index: from 86–7,179× slower to 1.17–2.5×;
  - writing: from 4.7–14.5× slower to 3.7–13.9×, almost unchanged. This is
    the biggest gap left (see "Where we are slower");
  - dense 256-pair intersections: from level with CRoaring's AVX2 build to
    about 5–12% ahead of it, and ahead of every other library;
  - dense kernels in cache: 1.2–1.5× slower than CRoaring AVX2, which is
    06c's work.
- **Open goals:** none. **Blockers:** none for this task. What is left is
  listed under "Where we are slower" and "What the next run should do
  first".

The verdict is `bazel build //...`: exit 0 at the final commit (see "What is
proven").

## What is proven

```sh
bazel build //...
```

That command exits 0 at every commit of this branch. The proof agent ran it
before each of its commits, and I ran it after each round; my bench-only
commits did not touch `src/` or `proofs/`. The last warm check, with
`infra/scripts/measure.sh warm //...`, took 9.0 s. A cold run,
`infra/scripts/measure.sh cold //...`, also exits 0 at commit `c5c2c82`
(the code is the same as at `49df169`). It checks:

- everything that was proved before this task;
- **`RoaringBitmap::and_len`** (`src/bitmap.rt`), with
  `ensures { result ≡ length (specs.and (specs.bitmap_values self.now) (specs.bitmap_values other.now)) }`.
  It allocates nothing: two pointers walk the keys, and each pair of equal
  keys goes to `Container::and_len`:
  - two bitsets: `count_ones` of the ANDed words;
  - two arrays: a two-pointer counting merge, or a binary search per value
    of the small side when it is over 64× smaller;
  - an array and a bitset: the array's values that the bitset contains;
  - an array and runs: one walk over the values and the runs together;
  - a run and a bitset: covered words by `count_ones`, the rest by
    `contains`;
  - two runs: one two-pointer walk summing the overlap lengths.

  The answers are in `proofs/AndLen.antt`, `Merge.antt`, `RunMerge.antt`,
  `RunCount.antt` and `Fill.antt`.
- **Every Part 4 body.** Each one is listed with its proof file in
  [the Part 4 notes](06a-part4-notes.md).

No contract on an existing public function or type changed.
`git diff main -- src` shows new functions only, two `to_array` functions
moved unchanged, and the private `Container::scan` deleted. No `ensures`,
`requires`, `ghost` or `#[total]` line of an existing item was changed or
removed. Nothing uses `unproved`, `proved = False`, `axioms` or `--unproved`.

## The libraries (Part 1)

| Implementation | Pin | Build | Bazel target |
|---|---|---|---|
| CRoaring, default | v5.7.1 amalgamation: `roaring.c` sha256 `1b9e65363c29215fd25e4dfeb672ce9ace2fcd39b4541f40021cd15dfe1c8867`, `roaring.h` sha256 `79c46356ca7ad2346c385e878c84585ed06eb4369d3bee7aba156f5d5a02b1f6` | `cc_library`, `-O3`. It picks AVX-512 at run time: `croaring_hardware_support() = 3` | `//experiments/bench:bench_croaring_default` |
| CRoaring, AVX2 | the same files | the same, plus `CROARING_COMPILER_SUPPORTS_AVX512=0`. The harness prints `croaring_hardware_support() = 1` | `//experiments/bench:bench_croaring_avx2` |
| roaring-rs | 0.12.0, `.crate` sha256 `eccfaa25083dbde9444486adda410c9cd23565d7f54a2df916c0bdf4bee44931`, through `crate_universe` and a hand-written `Cargo.lock` | rules_rust 0.74.0, stable Rust 1.92.0, `-Copt-level=3`, default features. `fearless_simd` picks `Level::Avx512` | `//experiments/bench/rust:bench_roaring_rs` |
| Roaring for Go | `github.com/RoaringBitmap/roaring/v2 v2.34.0`, `h1:skfME6MO8OUV8SHAoYeUqgEm8hYQNNBVH/Y6RkqfdUA=` | rules_go 0.59.0, gazelle 0.47.0, Go 1.24.4, default build | `//experiments/bench/go:bench_go` |
| roarproof | this branch; Rattle compiler `3237c1496` | `rattle_binary`, `o3 = True`, Rust dialect harness | `//experiments/bench/roarproof:bench_roarproof` |

The inputs are pinned too:

- real data: `RoaringBitmap/real-roaring-datasets` at
  `929d8088817840f43ffaa8592b49373b5a2d43b2`, archive sha256
  `6eda10d3cbd9eed98d4c248dd18e7801ce0fa51570ca011b407efb0a136c6960`. It is
  fetched by Bazel and never committed, because the repository has no licence;
- the synthetic sets: generated by `//experiments/bench:gen`.

Machine:

- Intel Xeon Platinum 8488C (`bench_croaring_default machine`), 8 online CPUs;
- kernel 6.18.65-135.196.amzn2023.x86_64;
- glibc defaults, with no tunables.

### Input hashes

SHA-256 of the set files that every harness reads, printed by
`bazel run //experiments/bench:hash_inputs` and kept in
`docs/bench/results-06a/hashes.txt`:

| Input | SHA-256 |
|---|---|
| sparse (seed 3) | `2efa08287b9a781aa1272641b7027ac5b41400258bdf0d91f09fa080786d6a47` |
| dense1 (seed 1) | `d4033e913a3d5a785fc2c01f4e05ab883d45ef11ab2ce51feabe2bbcc765edeb` |
| dense2 (seed 2) | `543ea1a50a196b5b91fec99bb2bbf8613f45786b86aebf406b22216be6a6c11c` |
| dense1_hot | `3dd86f725c902963398ad83059b1203c4d9174f7d584ae6de7d8305735a9eb36` |
| dense2_hot | `bdc8f936abf03bd4de39ee31427efd403a77531ec80f39d8d186a5290dd39e52` |
| runs (seed 4) | `334a626e17306447b6481bffd94e5926ff9a447032bd7200426a7622f139f9b1` |
| census-income | `3f8ec5dfe6bd8b30b2822a49055a571df871880d0d4a64b60905fc387e5e239d` |
| census-income_srt | `2055edd6584e023395799df38fedf233901101544b048bd53aece7fec14d3430` |
| census1881 | `a2def85fe6eb590116de1e53b3449f55f88e5b0725521cdc2532042c5e4502e3` |
| census1881_srt | `b9e4138013cf21b9b0953d7cbe264b6564d9fdbaa2307755fafc17b091d46482` |
| dimension_003 | `f5ff0816a9f4203cc52268cb61205075d7e6684f9dd0c57658b5ed1c5d2b41f4` |
| dimension_008 | `0b1ea7b006f82960529b7f1ce175fc71c8faff4710bad786ab67c7ff935ce486` |
| dimension_033 | `e66b1e57968c2378ae664a0edfc981403cb78988cc9efd1b6e2815fa4f9deafb` |
| uscensus2000 | `fe5d1aa0ac75f13b8daf1f63edef3b0b771dd438f121d6951cda6aa24471f7c9` |
| weather_sept_85 | `cd04f5c015b9417c84c79ceeec8f8db7ee5cc73c7702fba85d1b8c0c66e10a10` |
| weather_sept_85_srt | `26bc4e996977f2bcde8fc6e5a6d2e153c36f39c93dfc355c3e93534753fb4c7f` |
| wikileaks-noquotes | `eebdf1a7b505c3423c048e813b447be876311e48ea589ee1d568c6d8d546341c` |
| wikileaks-noquotes_srt | `e6445ed81d03f4ad31b46e21e4f13453bf5f3e9793b00ec16eb1725790a7ed89` |
| scripts.bin (`gen scripts 20261220 10000`) | `bdf5ee350a154ba9bca7d1cd6cbd213ca61a61724d16759bb45fb3813d81a9de` |
| second script file (`gen scripts 1 20000`) | `835a48accb9ae99d50ba9427abf306bbde6e7c3fdbe00b07ba06131dbcb28f89` |

The synthetic sets hold:

- sparse: 9,988,459 IDs, 10M uniform draws with the duplicates removed;
- dense1 and dense2: each about 8.39M IDs, every position of `[0, 2^24)` with
  probability 1/2;
- runs: 33,607,668 IDs, runs and gaps of 1–1,000 over `[0, 2^26)`;
- the `_hot` files: the first block of each dense set (see below).

## How the tables were made

```sh
bazel build //experiments/bench:bench
D=bazel-bin/experiments/bench/data
bazel-bin/experiments/bench/bench_croaring_avx2    suite $D all 7 > final-croaring-avx2.txt
bazel-bin/experiments/bench/bench_croaring_default suite $D all 7 > final-croaring-default.txt
bazel-bin/experiments/bench/rust/bench_roaring_rs  suite $D all 7 > final-roaring-rs.txt
bazel-bin/experiments/bench/go/bench_go_/bench_go  suite $D all 7 > final-go.txt
bazel-bin/experiments/bench/roarproof/bench_roarproof suite $D all 7 > final-roarproof.txt
bazel-bin/experiments/bench/report final-*.txt > tables-final.md
```

- `tables-end.md` was made the same way, with `end-roarproof.txt` in place
  of `final-roarproof.txt`.
- The CRoaring harness gained a `stats` mode after its timings. The timed
  code did not change.
- Each harness was run alone on an otherwise idle box: one untimed warm-up
  pass, then 7 timed passes. Every table shows the median, and the full tables
  also give `[min–max]`.
- The other libraries' results were taken once, after round 1, on a quiet
  box. Their code did not change after that.
- roarproof was measured seven times, with the same command (writing
  `end-roarproof.txt` the last time):
  - before Part 4, with 1 timed pass, because a pass took up to 400 s. That
    run overlapped round 1's proof work;
  - after each of the five rounds, with 7 passes;
  - at the final commit, with 7 passes.
- The raw files and the generated tables are in `docs/bench/results-06a/`:
  - `before-roarproof.txt` and `tables-before.md`;
  - `after-roarproof.txt` and `tables-after.md` (round 1);
  - `final-roarproof.txt` and `tables-final.md` (round 2);
  - `r3-`, `r4-` and `r5-roarproof.txt`, with their `tables-r*.md`;
  - `end-roarproof.txt` and `tables-end.md` (the final commit, `49df169`);
  - the four `final-*.txt` files of the other libraries;
  - `keepmem-*.txt`, `rss.txt`, `container-stats.txt`, `hashes.txt` and
    `cross-reading.txt`.
- `report` also compares the results: every implementation's cardinality or
  checksum for the same operation and input must be equal. Over 1,000 pairs of
  implementations there were 0 mismatches, in every table set.

## Cross-reading (Part 3)

```sh
S=bazel-bin/experiments/bench/data/scripts.bin     # gen scripts 20261220 10000
H run $S W.blobs           # for each harness H, writing W.blobs
H read W.blobs W.by-H      # for each harness H and each W.blobs
sha256sum *.by-*
```

| | Run 1 | Run 2 |
|---|---|---|
| Seed, scripts | `20261220`, 10,000 | `1`, 20,000 |
| Results (4 bitmaps per script) | 40,000 | 80,000 |
| Refused by any reader | 0 | 0 |
| Empty results | 10,126 | 20,328 |
| Values in all | 216,695,598 | 435,799,384 |
| SHA-256 of every one of the 16 values files | `84b9e73c…8297a5` | `599cd0d7…665951` |
| Mismatches | **0** | **0** |

- Each script runs 1–12 random steps over a pool of 4 bitmaps. The steps are
  insert, remove, insert a range, `and`, `or`, `xor`, `andnot`, remove the
  first *x* values, and run-optimize. The pool starts with array, bitset and
  run blocks.
- Every library ran every script, serialized each result, and read every
  library's bytes with its validating reader:
  - CRoaring: `roaring_bitmap_portable_deserialize_safe`, then
    `internal_validate`;
  - roaring-rs: `deserialize_from`;
  - Go: `ReadFrom`, then `Validate`;
  - roarproof: `deserialize`.
- Each run was repeated with the roarproof binary as it changed. Run 1 used
  the binary before Part 4, after rounds 1, 2 and 3, and at the end. Run 2
  used it after rounds 2 and 3, and at the end. Every time, all 16 cells
  gave the same hash.
- Byte-identical output: with the final binary, our blobs equal CRoaring's
  in 25,123 of 40,000 results (run 1) and 50,278 of 80,000 (run 2). Of the rest, ours
  is smaller in 28 (run 1) and 49 (run 2) and larger in all the others: 250
  MB against 151 MB in run 1. There are two reasons. Our harness inserts a
  range value by value, because roarproof has no `insert_range`. Our
  operations' results also stay arrays or bitsets where CRoaring keeps runs.
  Both are valid portable bitmaps, since every reader read them.
- Official test files: `bitmapwithruns.bin` and `bitmapwithoutruns.bin`
  (`experiments/format-testdata`) are read and written back byte for byte by
  all four. roarproof checks this with
  `bazel run //experiments/interop:interop < FILE`, which prints `OK`; the
  others with their harness's `roundtrip` mode.

No mismatch, so there is nothing to minimize. Our specification agrees with
all three mainstream libraries on every case tried.

## The tables

All medians of 7 timed passes (before Part 4: 1 pass). "Before" is the
branch's starting point (`main`). "End" is the final commit. The other
libraries' figures are the same in every column, since their code didn't
change. The full tables, with `[min–max]`, the allocation counts and the
output bytes for every input, are in `docs/bench/results-06a/`:

- `tables-before.md` (before);
- `tables-after.md` (round 1);
- `tables-final.md` (round 2);
- `tables-r3.md`, `tables-r4.md` and `tables-r5.md` (rounds 3 to 5);
- `tables-end.md` (end).

CPU: Intel Xeon Platinum 8488C. The seeds and input hashes are listed above.

### 1. Dense intersections

Synthetic, 256 pairs of bitset containers (dense1 × dense2), in ns per
container pair:

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, before Part 4 | 942 | 941 (`and().len()`) | 942 | 944 | 958 |
| roarproof, end | **866** | 549 | **867** | **867** | **879** |
| CRoaring AVX2 | 986 | 533 | 908 | 908 | 908 |
| CRoaring default (AVX-512) | 2820 | **494** | 2737 | 2731 | 2740 |
| roaring-rs | 2752 | 732 | 2734 | 2737 | 2737 |
| Roaring for Go | 1496 | 510 | 1314 | 1495 | 1502 |

- **We are level with or ahead of every library on the four materializing
  operations.** Our bitset code was the same in round 4, round 5 and the end
  build, yet it measured 797–870 ns for `and` and 486–549 for the count
  across those three runs. Ours runs unpinned, so read about ±8% as noise.
- **Why CRoaring default and roaring-rs are slow here:** glibc returns each
  8 KiB result to the kernel, and the next one page-faults. With
  `keepmem` (no trimming), CRoaring default takes 942–955 ns
  (`keepmem-default.txt`). We don't pay this, because Rattle's allocator is
  its own.

One pair, in cache (`hot`: the first block of each set), in ns per container
pair. This row compares the kernels:

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, round 1 | 636 | 258 | 645 | 647 | 720 |
| roarproof, end | 492 | 268 | 498 | 498 | 540 |
| CRoaring AVX2 | 414 | 183 | 356 | 363 | 359 |
| CRoaring default (AVX-512) | **299** | 77.8 | **299** | **293** | **269** |
| roaring-rs | 819 | 725 | 820 | 820 | 820 |
| Roaring for Go | 1042 | **76.0** | 1033 | 1122 | 1115 |

The hot row did not exist before Part 4.

Real data, successive `op(B[i], B[i+1])` over each set, all container kinds,
in µs per pass. `and`:

| Data set | before | end | CRoaring AVX2 | CRoaring default | roaring-rs | Go | end ÷ fastest |
|---|---|---|---|---|---|---|---|
| census-income | 178,762 | 3,589 | 636 | 575 | 894 | 1,730 | 6.24× |
| census-income_srt | 1,215,266 | 1,124 | 410 | 413 | 963 | 750 | 2.74× |
| census1881 | 310 | 22.1 | 10.9 | 11.1 | 18.4 | 14.7 | 2.03× |
| census1881_srt | 12,389 | 14.2 | 22.8 | 25.0 | 25.6 | 29.2 | **1.00×** |
| dimension_003 | 71,437 | 219 | 653 | 600 | 311 | 579 | **1.00×** |
| dimension_008 | 284,962 | 198 | 402 | 427 | 319 | 667 | **1.00×** |
| dimension_033 | 367,339 | 54.3 | 88.0 | 96.8 | 83.1 | 151 | **1.00×** |
| uscensus2000 | 11.9 | 8.13 | 9.73 | 8.80 | 10.7 | 11.0 | **1.00×** |
| weather_sept_85 | 68,806 | 8,675 | 2,097 | 1,952 | 2,676 | 6,620 | 4.44× |
| weather_sept_85_srt | 2,391,607 | 1,107 | 597 | 595 | 912 | 1,075 | 1.86× |
| wikileaks-noquotes | 843,102 | 168 | 168 | 160 | 185 | 275 | 1.05× |
| wikileaks-noquotes_srt | 112,934 | 38.5 | 54.1 | 59.3 | 50.2 | 85.2 | **1.00×** |

1.00× means we are the fastest. Our time ÷ the fastest library's, for every
operation, before → end:

| Data set | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| census-income | 311 → 6.24 | 381 → 4.05 | 1,247 → 3.95 | 1,018 → 2.79 | 1,192 → 5.98 |
| census-income_srt | 2,965 → 2.74 | 3,801 → 1.28 | 3,324 → 3.03 | 3,289 → 3.58 | 4,582 → 3.24 |
| census1881 | 28 → 2.03 | 131 → 4.86 | 157 → 1.00 | 188 → 1.00 | 299 → 1.21 |
| census1881_srt | 543 → 1.00 | 2,191 → 1.85 | 8,566 → 1.00 | 5,085 → 1.00 | 4,350 → 1.00 |
| dimension_003 | 229 → 1.00 | 440 → 1.04 | 1,187 → 1.00 | 1,285 → 1.00 | 839 → 1.00 |
| dimension_008 | 894 → 1.00 | 3,027 → 1.00 | 987 → 1.45 | 759 → 1.26 | 1,060 → 1.16 |
| dimension_033 | 4,420 → 1.00 | 7,188 → 1.00 | 2,504 → 1.19 | 2,478 → 2.01 | 2,587 → 1.04 |
| uscensus2000 | 1.35 → 1.00 | 5.34 → 3.56 | 1.98 → 1.00 | 1.95 → 1.00 | 2.15 → 1.00 |
| weather_sept_85 | 35 → 4.44 | 42 → 3.96 | 305 → 3.40 | 204 → 2.29 | 354 → 4.62 |
| weather_sept_85_srt | 4,023 → 1.86 | 5,251 → 1.11 | 6,163 → 3.01 | 3,941 → 3.62 | 4,408 → 2.45 |
| wikileaks-noquotes | 5,259 → 1.05 | 6,027 → 1.00 | 4,615 → 1.22 | 4,627 → 2.33 | 4,730 → 1.53 |
| wikileaks-noquotes_srt | 2,248 → 1.00 | 7,642 → 1.00 | 1,453 → 1.00 | 1,758 → 1.48 | 1,971 → 1.00 |

- **Where we win:** of the 60 cells, we are the fastest in 23 (1.00×) and
  within 1.25× in 8 more. The rest are the sets that mix arrays and bitsets
  (census-income, weather_sept_85), the counts on array-only sets
  (census1881, about 700 values per container; uscensus2000, about 3), and
  run × run `or`/`xor`/`andnot` on the `_srt` sets.
- **Allocations per operation, dense synthetic:** CRoaring 514, roaring-rs
  263, Go 535; roarproof n/a (see the decisions below).

### 2. Writing an existing bitmap

Output GB/s:

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof, before Part 4 | 1.05 | 1.90 | 1.29 | 1.22 |
| roarproof, end | 1.10 | 2.41 | 1.32 | 1.48 |
| CRoaring AVX2 | 15.0 | 8.24 | 9.97 | **7.32** |
| CRoaring default | **15.2** | 8.13 | **10.1** | 6.97 |
| roaring-rs | 14.6 | **8.92** | 2.32 | 5.73 |
| Roaring for Go | 3.38 | 2.16 | 1.24 | 2.45 |
| `memcpy` of the same bytes | 16.3 | 15.7 | 47.0 | 13.7 |
| roarproof end ÷ fastest library | 13.9× slower | 3.7× slower | 7.7× slower | 4.9× slower |

Output bytes are identical across all five implementations for every input
(an excess of +0). Allocations per bitmap: CRoaring 1, roaring-rs 1.0–2.3,
Go 3–1,032. Ours, by design: 1 (`serialize` reserves `serialized_size()`
once, since round 2).

### 3. Building an index

From sorted, distinct IDs to portable bytes, in ns per ID:

| Implementation | dense1 | sparse | runs | real data (all 12 sets' bitmaps) |
|---|---|---|---|---|
| roarproof `from_slice` + `run_optimize` + `serialize`, before | 8,445 | 39,876 | 297 | 2,799 |
| the same, round 1 | 13.7 | 39.9 | 21.5 | 13.2 |
| the same, end | 6.28 | 6.50 | 8.59 | 8.21 |
| CRoaring `of_ptr`, `run_optimize`, `portable_serialize` (AVX2 / default) | 4.23 / 4.18 | 5.78 / 5.73 | 4.16 / 4.17 | 4.46 / 4.46 |
| roaring-rs `from_sorted_iter`, `optimize`, `serialize_into` | **3.32** | **5.55** | **3.46** | **3.93** |
| Go `AddMany`, `RunOptimize`, `ToBytes` | 3.43 | 6.38 | 3.48 | 3.97 |
| roarproof end ÷ fastest | 1.89× | 1.17× | 2.48× | 2.09× |

Bytes: identical everywhere (an excess of +0).

Allocations per bitmap:

| Implementation | sparse | dense | runs |
|---|---|---|---|
| CRoaring | 703,546 | 5,898 | 25,612 |
| roaring-rs | 457,203 | 3,336 | 19,103 |
| Go | 522,804 | 4,131 | 19,496 |
| roarproof | n/a | n/a | n/a |

On the real sets the counts are 11–211 per bitmap.

Peak RSS, one process per workload (`H build SET`), in kB, sparse / dense1 /
runs. Each figure includes the loaded input, which is 40, 34 and 134 MB:

| Implementation | sparse | dense1 | runs |
|---|---|---|---|
| CRoaring | 90,004 | 39,872 | 141,692 |
| roaring-rs | 97,388 | 67,684 | 264,532 |
| Go | 183,860 | 68,980 | 266,804 |
| roarproof | 113,388 | 82,484 | 263,092 |

## Where we are slower, by how much, and why

The container mix of every input, from CRoaring's statistics after
`run_optimize`, is in `docs/bench/results-06a/container-stats.txt`
(`bench_croaring_avx2 stats DIR`). I used it to attribute the gaps below. I
had no profiler, so each "why" is an inference from that mix and from the
code, not a measurement.

1. **Writing: 3.7–13.9× slower than the fastest library** (1.1–2.4 GB/s,
   against 7–15).
   - Why: `serialize` writes a byte at a time with `Vec::push`, which checks
     capacity and bounds on every byte; a `u64` takes eight pushes. CRoaring
     and roaring-rs `memcpy` each container's payload, and on bitsets they
     reach `memcpy`'s speed.
   - Rattle's std has no bulk copy we could prove against: `resize` and
     `extend_from_slice` are specified through `Clone` and add one element at
     a time.
   - This is the biggest gap left. Closing it needs either a std primitive
     that copies a `&[u64]` or a `&[u16]` into a `Vec<u8>` with a contract,
     or a writer by index into a buffer sized up front.
2. **Building: 1.17× (sparse) to 2.5× (run-heavy) slower.**
   - Why: `from_slice` inserts value by value. Each value costs a key check
     (in-order values hit the last-entry fast path), a container insert with
     its checks, and the array-to-bitset switch at 4,096. `run_optimize`
     then counts the runs and converts.
   - Writing is a small part of it: about 2 ms of 53 ms for dense1.
   - Task 06b's direct encoder replaces this whole path.
3. **Successive operations on the sets that mix arrays and bitsets:**
   census-income (553 arrays, 180 bitsets, 35 runs) and weather_sept_85
   (2,274 arrays, 561 bitsets) are 2.3–6.2× slower. The likely causes:
   - an array × bitset `or`/`xor`/`andnot` turns the array into a bitset (an
     8 KiB allocation and a fill), then goes word by word. CRoaring sets or
     flips the bits in a copy instead. Round 5 tried exactly that (copy the
     bitset, then `insert`/`remove` per value) and measured 3–16% *slower*,
     because of the per-value cost of `insert`. I took it out again in
     `49df169`;
   - array × array merges are scalar loops with two bounds checks and two
     reloads per step. CRoaring intersects arrays with SIMD shuffles, and
     both it and roaring-rs gallop;
   - `and_len` of an array with a bitset goes through `Container::contains`,
     one `match` per value.
4. **Counts on array-only data:** census1881 4.9×, uscensus2000 3.6×. The
   cause is the scalar counting merge above, and for uscensus2000 (about 3
   values per container, 2,221 containers) the fixed cost per container pair
   (dispatch, `check()`, the key walk).
5. **Run × run `or`/`xor`/`andnot` on `_srt` and wikileaks: 1.2–3.6×.**
   - `andnot` builds the complement of the second side first (one extra
     pass).
   - `xor` is `or` of the two `andnot`s: five passes and temporary run
     stores.
   - Every result goes through `from_runs` to pick the smallest kind. A
     single-pass merge for each would close most of this (see the Part 4
     notes, round 4, "Not single walks").
6. **Dense kernels, in cache:** 1.19–1.50× slower than CRoaring AVX2 on the
   materializing operations, 1.46× on the count. Against CRoaring AVX-512
   and Go's assembly popcount: 1.65–2.0× and 3.5×. Our kernels are scalar
   `u64` loops. This is task 06c.

Where we are now the fastest:

- dense 256-pair materializing operations, where memory is the limit and we
  pay no glibc page faults;
- `and` and its count on the run-heavy sets dimension_008, dimension_033,
  wikileaks-noquotes_srt and census1881_srt (`and` only), and on
  dimension_003, where the round-4 run × run walks are O(runs) without SIMD.
  census-income_srt and weather_sept_85_srt are still 1.1–2.7× slower, since
  they also hold arrays and big runs that touch bitset-heavy neighbours;
- the small-bitmap set uscensus2000 for `and`/`or`/`xor`/`andnot`.

## Part 4: what was replaced, before and after, proof cost

The details are in [the Part 4 notes](06a-part4-notes.md). In short:

A background proof agent, briefed and measured by me, made the
replacements in five rounds. Each round was asked for after a measurement,
and aimed at the rows that dominated it. I timed each round as a whole, not
each commit, so the before and after times below are per round, with the
rows that the round's changes target.

| Round | What was replaced (commits) | Before → after (rows it targets) | Proof cost |
|---|---|---|---|
| 1 (`2759a87`) | `and_len` (Part 3b). `optimize` counts runs instead of always building them. Binary search for keys, arrays and runs. `to_vec` word by word for bitsets and run by run. `copy` keeps runs and bitsets. `push_last` | build sparse 39,876 → 39.9 ns/ID; build dense1 8,445 → 13.7; build runs 297 → 21.5; `or` census-income 875,855 → 60,440 µs; `and` dimension_033 367,339 → 6,880 µs; cross-reading `run` 165 s → 12 s | about 36 runs, about 1,460 new lines + 60 lines of invariants; 300 lines of old answers deleted; 12:58–13:41 |
| 2 (`3845a4c`…`4d1e57d`) | bitset × other goes word by word. `serialize` reserves once. Last-entry check before search. `and_len` run × run by rank and run × bitset by word. `RunStore::to_bitset` fills words. `Container::dense` routes big non-bitset pairs through bitsets. `run_count` skips empty words | build dense1 13.7 → 6.27 ns/ID, sparse 39.9 → 6.80, runs 21.5 → 8.52; `or` census-income 60,440 → 5,499 µs; `or` weather_sept_85 160,381 → 26,803; write sparse 2.07 → 2.48 GB/s | about 43 runs, about 1,100 lines (`Fill.antt`, `RunCount.antt`); 13:45–14:26 |
| 3 (`f7ea940`, `4831232`, `0ab83f9`) | array × array merges straight from the stores' slices, with one reserved output; `and_len` on two arrays by a counting merge | `or` weather_sept_85 26,803 → 9,126 µs; `and` count weather_sept_85 17,608 → 6,760; `or` census-income 5,499 → 2,831; `and` count census1881 51.5 → 18.7 | about 17 runs, about 116 lines; 14:40–14:50 |
| 4 (`1df712b`…`6751742`, `42bf070`) | bitset ops reserve 1,024 words. Run × run `and`, `and_len`, `or`, `andnot`, `xor` by walking the runs. Array × run `and_len` by one walk | dense 256-pair `and` 935 → 797 ns; hot `and` 643 → 493 ns; `and` dimension_033 1,635 → 58.3 µs; its count 414 → 32.2; `and` weather_sept_85_srt 4,977 → 1,135; `or` dimension_033 1,686 → 296 | about 35 runs, about 1,430 lines (`RunMerge.antt`); 14:57–15:31 |
| 5 (`08dc806`, `e725363`, `81dad9e`; `9f5572c` and `c74e616` taken back out of the dispatch in `49df169`) | array × bitset `and` and array `andnot` bitset by bit tests on the slice. A binary search when one array is over 64× smaller. Merge loops read the lengths once | `and` census1881 51.6 → 22.1 µs; `and` weather_sept_85 10,488 → 8,675; `and` census-income 3,721 → 3,589. The in-place bitset `or`/`xor`/`andnot` were slower (weather_sept_85 `or` 8,681 → 10,060) and are no longer called | about 20 runs, about 470 lines (`FastPaths.antt`); 15:32–15:46; my dispatch change: 1 build |

In total there were about 151 proof runs. A typical run took 5–10 s
(`.dev`) or 7–19 s (incremental `bazel build //...`). About 4,600 new lines
of proof went into `proofs/AndLen.antt`, `Speed.antt`, `Search.antt`,
`Expand.antt`, `Fill.antt`, `RunCount.antt`, `RunMerge.antt`,
`FastPaths.antt` and `Merge.antt`, plus loop invariants in
`Invariants.antt`. Every answer was written by hand in AnTT, and none of it
was weakened.

Not replaced (see "Where we are slower"):

- `serialize`'s byte-by-byte writer;
- `from_slice` building containers value by value (06b replaces it);
- `BitsetStore::run_count` per word;
- single-pass run × run `andnot`/`xor`;
- array × bitset `and_len` by direct bit test.

Proved but no longer called: `or_into`, `clear_from`, `flip_into`,
`runs_cheap`, `and_len_runs` and `rank`. They can be deleted, or kept for a
later attempt.

## Decisions where PROTOCOL.md is silent, or where we departed from it

- **No `taskset`.** It was not allowed in this session. The C, Rust and Go
  harnesses pin themselves to CPU 2 with `sched_setaffinity`, as
  `taskset -c 2` would; Go pins every thread found in `/proc/self/task`.
  Rattle's standard library has `sched_getaffinity` but no
  `sched_setaffinity`, so roarproof runs unpinned. It is single-threaded and
  the box was idle.
- **No `EXCLUSIVE=1`.** I had no way to set it. Instead I ran every
  measurement alone, with nothing else of mine running. The "before"
  roarproof run is the one exception: it overlapped proof work, and with times
  100–8,000× off that noise does not matter.
- **`-O3` rather than `-c opt`.** CRoaring is built with `copts = ["-O3"]`
  and Rust with `-Copt-level=3` in the toolchain. A `-c opt` build would
  change the configuration of the whole workspace and throw away Rattle's
  analysis cache. The code generated is the same as `-c opt` would give, apart
  from `NDEBUG`, which CRoaring's hot paths do not use.
- **Stable Rust 1.92.0,** not nightly, which rules_rust would only take with
  an extra flag on every build. **rules_go 0.59.0 and gazelle 0.47.0,** not
  the newest. The newest raise rules_cc to 0.2.26 and need Go 1.26, which
  would change the dependency graph of Rattle's own build.
- **Set-file format:** little-endian `u32` with a count before each bitmap,
  so that one file holds a whole real data set. A real data set's bitmaps are
  ordered by the number in each text file's name (`zip_to_set.py`).
- **Dense workload sizing:** each timed pass repeats the 256-pair operation
  100 times, so a pass lasts tens of milliseconds. The result is divided by
  25,600 container pairs.
- **The `hot` dense inputs** are not in the protocol. The 256-pair inputs are
  2 MiB each, and a materializing `and` writes 2 MiB more, so that workload is
  bound by memory and by page faults, not by the kernel. One pair (one block)
  fits in L1/L2 and shows the kernels. I report both.
- **glibc trimming (`keepmem`):** a diagnostic mode, not the protocol's
  number. glibc gives freed memory back to the system, so CRoaring's default
  build and roaring-rs pay page faults on every 8 KiB result container:
  2.7–2.8 µs per pair, where the AVX2 build takes 0.9–1.0 µs. With
  `mallopt(M_TRIM_THRESHOLD/M_MMAP_THRESHOLD)` set by the `keepmem` prefix,
  CRoaring default drops to 942–955 ns per pair. The tables use glibc's
  defaults for every library.
- **Allocations** are counted over the whole timed region, output buffers
  included, and divided per bitmap or per operation. roarproof shows "n/a"
  (Rattle's allocator has no hook). By design it allocates, per bitmap:
  - one `Vec` per container, plus the key and container vectors;
  - one output `Vec` for `serialize`;
  - for each materializing operation, per result container:
    - one output `Vec` (array merges, the run × run walks, and bitset
      words);
    - plus one temporary 8 KiB bitset when an array or a run meets a bitset,
      or when a non-bitset pair holds over 2,048 values;
    - plus a few temporary run stores for run × run `andnot` and `xor`;
    - plus the result bitmap's entry `Vec`.

  `and_len` allocates nothing.
- **Peak RSS:** the suite runs every workload in one process, so its RSS
  column is cumulative and not comparable between rows.
  `docs/bench/results-06a/rss.txt` has single-workload processes for the build
  workload (`H build SET`), for every implementation. They are in the
  "Building an index" table above.
- **Our build workload** is `from_slice`, then `run_optimize`, then
  `serialize`. `encode_sorted` and `encode_sorted_checked` are task 06b's.
- **The C port of our encoder** is task 06b's, since the encoder does not
  exist yet. Its README row stays `_tbd_`.
- **Go writing** uses `ToBytes`, as the protocol says, which sizes the buffer
  itself.
- **Cross-reading reads everything with each library's validating reader,**
  and writes `0xFFFFFFFF` for a refused blob, so that a refusal would show up
  as a mismatch.

## Licences of third-party code and data

None of it is committed. Bazel fetches it, pinned by hash in `MODULE.bazel`.

| Component | Licence |
|---|---|
| CRoaring v5.7.1 | Apache-2.0 OR MIT |
| roaring-rs 0.12.0 | MIT OR Apache-2.0 |
| Roaring for Go v2.34.0 | Apache-2.0 |
| `github.com/bits-and-blooms/bitset` v1.24.4 (Go roaring's dependency) | BSD-3-Clause |
| `golang.org/x/sys` v0.30.0 | BSD-3-Clause |
| Rust crates in `experiments/bench/rust/Cargo.lock`: `bytemuck` 1.25.2, `byteorder` 1.5.0, `fearless_simd` 1.2.0, `fearless_simd_macros` 0.1.0, `libm` 0.2.16, `proc-macro2` 1.0.107, `quote` 1.0.47, `syn` 3.0.9, `unicode-ident` 1.0.24 | as declared on crates.io: `bytemuck` Zlib OR Apache-2.0 OR MIT; `byteorder` Unlicense OR MIT; `libm` MIT; `unicode-ident` (MIT OR Apache-2.0) AND Unicode-3.0; the others MIT OR Apache-2.0. I could not open the fetched `Cargo.toml` files to check them in this session, because reads outside the workspace were blocked. Check them before anything is redistributed |
| `real-roaring-datasets` | no licence file, so only fetched at build time and never committed |
| Bazel rules (rules_cc, rules_shell, rules_rust, rules_go, gazelle) | Apache-2.0 |

All harness code is new, under `experiments/bench/`, and carries
`SPDX-License-Identifier: Apache-2.0`.

## What tasks 06b and 06c should know

**For 06b (the direct encoder):**

- **The target to beat is roaring-rs and Go.** They take 3.3–3.5 ns per ID on
  dense and run-heavy input, and 5.6 ns on sparse. CRoaring takes 4.2–5.8.
  Ours, `from_slice` + `run_optimize` + `serialize`, takes 6.3 (dense), 6.5
  (sparse) and 8.6 (run-heavy) ns per ID, and 8.2 on real data. The
  README's targets are 1.5× faster than the fastest library on sparse and
  dense, and 5× on run-heavy: about 2.2–3.7 ns per ID and 0.7 ns per ID.
- **Our cost is almost all in `from_slice`, not in writing.** For dense1,
  `serialize` writes 2.1 MB at about 1.1 GB/s, so about 1.9 ms out of 53 ms
  (8.4M IDs at 6.3 ns). For runs, the output is 280 KB. So the encoder's gain
  comes from not building containers value by value, and the byte writer
  matters less. On sparse input the output is 20.5 MB, about 8.5 ms of 65 ms.
- **Writing bytes is slow in Rattle today.** `Vec::push` per byte gives
  1.1–2.4 GB/s, against 15 GB/s for CRoaring on bitsets and 16 GB/s for
  `memcpy`. Rattle's `Vec::resize` and `extend_from_slice` are specified
  through `Clone`, and they also add one element at a time (see the Part 4
  notes). An encoder that writes into one buffer, sized in its first pass,
  still needs a fast way to put a `u64` or a `[u16]` slice into it. Look for
  one in the Rattle std, or write a proved `put_u64_le` by index.
- **Every library's output is byte-identical** for every input: an excess of
  +0 bytes everywhere. All four pick the same container kinds once runs are
  optimized. The `smallest` clause has to match that, and it will be easy to
  check against `bench_croaring_* build`.
- **Allocation counts per bitmap** (build): CRoaring 703,546 on sparse, 5,898
  on dense, 25,612 on runs; roaring-rs 457k / 3.3k / 19k; Go 523k / 4.1k /
  19.5k. The target is 1.
- **The harnesses already have a slot for the encoder.** Add the
  `encode_sorted` call to `experiments/bench/roarproof/src/main.rs`, `build`
  mode, as another `op`. `report` will show it as a separate implementation
  if the `impl` field differs. The C port goes in `experiments/bench/c/`,
  built with CRoaring's AVX2 flags.

**For 06c (the dense kernels):**

- **The 256-pair dense workload is bound by memory, not by the kernel.** We
  are already ahead of CRoaring's AVX2 build there: 797–879 ns per pair on
  the four materializing operations, against 908–986. We are also ahead of
  roaring-rs, CRoaring's default build and Go, which pay glibc page faults
  (2.7 µs). A better kernel will barely move that row; only the count (549
  against 494) has room.
- **The `hot` row (one pair, in cache) is the real kernel comparison.**
  - Ours: 492 ns `and`, 268 `and_count`, 498 `or`, 498 `xor`, 540
    `andnot`.
  - CRoaring AVX2: 414 / 183 / 356 / 363 / 359.
  - CRoaring AVX-512: 299 / 78 / 299 / 293 / 269.
  - Go's `and_count` (AVX2 popcount in assembly): 76.

  So the README's targets (within 10% of CRoaring's AVX2 and AVX-512 builds)
  mean:
  - against AVX2: 1.1–1.4× faster on the materializing operations, and 1.3×
    on the count;
  - against AVX-512: 1.5–1.8× and 3.1×.
- **What a materializing op costs besides the AND.** Our word loop already
  counts as it goes, and `len()` is cached, so no second pass is needed. What
  remains:
  - a checked `push` per word into the output;
  - the output allocation. Since round 4, the 1,024 words are reserved once
    (`reserve_exact(1024)`), which took the hot `and` from 643 to 493 ns and
    the 256-pair `and` from 935 to 797. Before that, the `Vec` grew from
    empty about 11 times per result;
  - for a result of at most 4,096 values, `to_array` (`from_bitset`).

  A 06c kernel will need an output it can write a vector at a time, and that
  is the API to design first.
- **`and_len` on bitsets** is already a plain `count_ones` loop over the
  ANDed words. It is 258–268 ns hot, against 183 ns for CRoaring AVX2. A
  vectorized popcount (Harley–Seal, or `vpopcntq` on AVX-512) is the gap.
- **Ours runs unpinned.** Rattle's std has no `sched_setaffinity`. On the
  256-pair rows, three builds with identical bitset code measured 797–870 ns
  for `and` and 486–549 ns for the count, a spread of about ±8%. The hot rows
  vary much less (492–497). Compare kernels on the hot rows, or add an
  affinity call to Rattle's std upstream.

## Time, proof runs

- **Wall clock:** 12:44 to 16:10 UTC, about 3 h 25 min in all.
  - Setup, Bazel and the harnesses: 12:44–13:10.
  - Pre-Part-4 tables and cross-reading: 13:10–13:55.
  - Part 4, in five rounds: 12:58–15:46. This overlapped my measuring, which
    ran between rounds.
  - Final measurements, the report and the README: 15:46–16:10.
- **Proof runs:**
  - about 151 by the proof agent (`.dev` runs and incremental
    `bazel build //...`);
  - 9 `bazel build //...` verdicts of my own (`infra/scripts/measure.sh
    warm //...`): at the start, after each round, and after the dispatch
    change;
  - about 8 builds of `//experiments/bench:bench`, which check the library's
    proofs again;
  - one cold verdict at the end (below).
- **Typical times:**
  - a `.dev` run: 5–10 s;
  - an incremental `bazel build //...`: 7–19 s;
  - the first warm `bazel build //...` of the run: 31.6 s;
  - the cold `bazel build //...` (`measure.sh cold //...`, which runs
    `bazel clean --expunge` first): 5.8 s, exit 0. The critical path was
    0.5 s, so Bazel's disk cache, which survives the expunge, still served
    the actions. This is not a from-scratch proof time.
- **Benchmark time:**
  - one roarproof suite (R = 7): about 1–2 minutes at the end. Before
    Part 4, a single pass of the build workload on sparse input alone took
    398 s;
  - a cross-reading run of 10,000 scripts: about 12 s for ours to run them,
    and 1–2 s per reader.
- **Disk:** the values files of the cross-reading are 0.9–1.7 GB each, and
  32 of them filled the 100 GB disk once. I deleted each set after hashing
  it, and the hashes are in `docs/bench/results-06a/cross-reading.txt`. The
  next run should keep `bazel-scratch/` small in the same way.

## What the next run should do first

1. **06b (the encoder):** read "What tasks 06b and 06c should know" above.
   Add `encode_sorted` and `encode_sorted_checked` as new `op`s in
   `experiments/bench/roarproof/src/main.rs` (`build` mode), and add the C
   port beside `croaring_harness.c`. Re-run only the build workload:
   `bench_* suite DIR build 7`. The other libraries' numbers in
   `docs/bench/results-06a/final-*.txt` stay valid.
2. **A fast, proved byte writer.** This is the biggest gap left, and both
   `serialize` and the encoder need it. Either find or ask for a Rattle std
   primitive that copies `&[u64]` or `&[u16]` into a `Vec<u8>` with a
   contract, or prove a writer by index into a buffer sized up front.
   Measure with `bench_roarproof suite DIR write 7`.
3. **What is left on the successive tables,** in order of size:
   - array × bitset `or`/`xor`/`andnot` without the 8 KiB temporary bitset,
     but faster than round 5's copy-and-insert. Perhaps set bits word by
     word from the array, grouping values by word;
   - a tighter array × array merge loop that keeps the current values
     between steps;
   - single-pass run × run `andnot`/`xor`;
   - array × bitset `and_len` by direct bit tests.
4. **Clean-up, which could be its own small task:**
   - delete the proved but unused `or_into`, `clear_from`, `flip_into`,
     `runs_cheap`, `and_len_runs` and `rank`, or keep them for the next
     attempt;
   - `bazel mod tidy` suggests adding `com_github_bits_and_blooms_bitset`
     and `org_golang_x_sys` to the `use_repo(go_deps, …)` call. This is a
     harmless warning, and I left it, since only Go roaring needs them.
5. **Upstream (not this repo):**
   - a `sched_setaffinity` in Rattle's std, so that `bench_roarproof` can pin
     itself like the others;
   - an allocation-count hook in Rattle's allocator.

## Review notes (added at review, 2026-12-21)

- **Verdict, independently:** a fresh clone of `7810487` on the dev box,
  with no disk cache, `bazel build --define checked=off //...`: exit 0 in
  4 min 57 s. Three bugs planted in new code (an off-by-one in
  `merge::and_len`, `RunStore::or_runs` dropping each run's last value, and
  `or_runs` leaving adjacent runs unmerged) were each refused.
- **Contracts:** all 128 public functions on `main` keep their signatures
  and contracts; `and_len` is the one new public function, with the
  contract the task gives.
- **The numbers reproduce:** the five harnesses, rebuilt from that clone
  and run one at a time under `taskset -c 2` (ours pinned too), give a
  geometric mean over all 100 comparisons of 1.69 times the fastest
  library's time, against 1.72 from this run's files, with 30 wins against
  29.
- **A correction:** Rattle's `Vec` does have bulk appends with plain
  contracts, `Vec<u8>::extend_from_bytes` and `Vec<T: Copy>::extend_from_copies`
  (`ensures { self.new ≡ self.old ++ values.now }`, in
  `../rattle/rattle/library/alloc/src/vec/copying.rt`). "Where we are
  slower" and "What tasks 06b and 06c should know" say otherwise.
- **A difference in builds:** Rattle compiles all of roarproof for
  x86-64-v3 (the binary uses BMI2 and AVX2 throughout), while CRoaring and
  roaring-rs compile their general code for baseline x86-64 and choose only
  their SIMD kernels at run time. A claim to be the fastest needs each
  library built for x86-64-v3 too.
- **The agent's exit status 1** came from Claude Code failing to save its
  transcript after the disk filled; the session itself ended normally.
