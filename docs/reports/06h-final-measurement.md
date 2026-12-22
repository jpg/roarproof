<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06h: the final measurement — report

Branch `agent/06h-final-measurement-20261221T064846Z`, on `main` at `609282e`
(tasks 06a–06g merged). No code in `src/`, `specs/` or `proofs/` changed:
`git diff main -- src specs proofs` is empty. Raw runs and every table are in
`docs/bench/results-06h/` (see its README). The README's "How we'll compare
them" now has this task's tables and findings.

## What is proven

Nothing new is proven, and nothing proven changed. The library's proofs, and
the proofs of the roarproof harness (`experiments/bench/roarproof`, whose
`main.rs` gained the `load4` and `readopen` modes), pass:

    bazel build //...

run as `infra/scripts/measure.sh warm //...`: `Exit status: 0`, 0:06.52 wall
clock, on the tree committed with this report (0:10.71 on the commit before). `//experiments/bench:bench` and
`//experiments/bench/roarproof:bench_roarproof.avx512` (manual targets) also
built with exit 0.

## The answers the task asks for

**Does "fastest overall" hold?** Yes on this machine, as the protocol defines
it, against both:

| Comparisons | geometric mean of our time ÷ the fastest library build's | wins |
|---|---|---|
| 100 (dense 10, successive 60, write 15, build 15), usual calls | **0.742** | 61 |
| 100, each library's faster call, usual or in place | **0.855** | 51 |
| 115 (with loading), usual calls | **0.741** | 74 |
| 115, usual or in place | **0.838** | 64 |

Earlier tasks, over the same 100: 06a 1.69 (30 wins), 06b 1.25 (44), 06c 1.23
(45), 06d 1.01 (46), 06e 0.99 (46), 06f 0.80 (55), 06g 0.76 (59).

It is a mean, not a sweep: we lose 39 of the 100 against the usual calls and
49 against the in-place ones. What it would take to make it hold more firmly:

- **In-place calls of our own** (new public functions, not in this task).
  The libraries' own in-place calls take, against their usual calls
  (`inplace-gain.md`): `andnot` 0.51, `or` 0.86, `xor` 0.86, and `and` 1.12
  (CRoaring's in-place `and` is 1.7× *slower* than its usual one). An
  in-place `andnot` is where we lose most: no win in 12 sets, 1.82× behind on
  average, up to 6.3× (census1881) and 4.9× (uscensus2000), where CRoaring
  takes a few values out of a large bitmap that it owns. If ours gained what
  theirs do (2× on `andnot`, 14% on `or` and `xor`), the "with in place"
  number over 100 would move from 0.86 to about 0.76, from 12 rows at 2× and
  24 at 1.16×. That is an estimate, not a measurement. Lazy operations
  (CRoaring's `lazy_or` for unions of many bitmaps) are not in any workload,
  so the measurements say nothing about them.
- **The count in the cache** (3.1× behind CRoaring's AVX-512 kernel, 1.13×
  behind its AVX2 one): a Harley–Seal AVX2 count, or the AVX-512 build where
  the processor has it (1.2× behind).
- **Set operations on census-income and weather_sept_85** (1.4–3.0×), and
  census-income_srt (1.1–1.3×): these sets mix large arrays and bitsets.
  Tasks 06e–06g list the kernels CRoaring uses there (vectorised array
  merges, count-first bitset `and`/`andnot`).
- **Writing runs** (2.2×): keep runs in the format's byte order, or keep the
  count in `RunStore`.

**Which narrower claims hold with room to spare** (task 06h's figures; each
against every build of every library):

- **Building an index:** `encode_sorted` is faster on all 15 inputs, 3.1× to
  23×, 6.0× on average; `encode_sorted_checked` 2.1–4.9× on the four columns.
  The output is never larger (proved).
- **Loading a checked file:** fastest on 13 of 15, 1.36× faster on average,
  while checking more (below). The two it doesn't win are level (1.02).
- **Opening files in place and using a few:** `View::new` is fastest on 12
  of 15. Open-many-use-one is fastest on 10 of 12 sets, and 1.7–2.7× faster on
  the sets of many small bitmaps.
- **Dense operations that build a result, bound by memory:** 7–14% ahead of
  every library on 256 pairs.
- **Real-data set operations on many small bitmaps** (dimension_*,
  uscensus2000) and on wikileaks-noquotes: ahead on almost every operation,
  often by 1.3–2.7×.
- **Rejecting damaged files:** our readers refuse all 25 damaged files; each
  other reader accepts 5 to 7 of them.

Claims that **don't** have room: real-data `and` and `or` overall (0.87, 0.86,
with in-place `or` at 1.04), writing (1.22, behind), and the dense count.

**Other machines.** All of this is one Intel Sapphire Rapids core with
AVX-512. Claims that need a run on an AMD machine and on an Intel one without
AVX-512: every comparison with CRoaring's default build and roaring-rs (both
pick AVX-512 at run time here: `croaring_hardware_support() = 3`,
`fearless_simd Level::Avx512`), so the dense rows, the counts and the bitset
loads; the memory-bound rows (dense on 256 pairs, sparse loads), which depend
on the memory system; and the gap between our `Simd` and `asm fn` builds.
The encoder's lead (design-level, 3–23×) and the in-place gap are likely to
hold, but that is a prediction.

## Part 1: the full suite

All three workloads plus loading, against every build: CRoaring (AVX2 and
default, each at baseline and x86-64-v3), roaring-rs (default and -v3), Go
(default and `GOAMD64=v3`), the C port of the encoder, and roarproof.

**Machine:** `Intel(R) Xeon(R) Platinum 8488C`, 8 online CPUs, Linux
6.18.65-135.196.amzn2023.x86_64. **Inputs:** the same as task 06a (seeds
1/2 for dense, 20261220 for the scripts); their SHA-256 are in
`docs/bench/results-06h/hashes.txt` and equal task 06a's.

**Correctness first.** Before timing, the 10,000 scripts of seed 20261220
were run by all four libraries and each read every other's bytes: 16 outputs,
one SHA-256 (`84b9e73c…97a5`), 40,000 results, 0 mismatches
(`cross-reading.txt`). Then every table's result checks: 12,090 pairs of
implementations compared, 0 mismatches. That count is after the Go fix below.

**A mismatch, understood: Go's in-place `Xor` changes its argument.** The
first in-place runs gave Go a different `xor` count on census-income,
census-income_srt and weather_sept_85. `bench_go xorcheck` (fresh bitmaps per
pair, checked against the values) shows that in Roaring for Go v2.34.0
`a.Xor(b)` computes the right result but leaves `b` changed, in 41, 1 and 37
of 199 pairs (`go-xorcheck.txt`; `b` loses or gains values: 150,130 → 144,641
in one pair). `And`, `Or` and `AndNot` never do. In the harness that corrupted
`B[i+1]` for the pairs after it. The Go harness now gives each in-place call a
clone of its argument, made outside the timed region, and those rows were
rerun. The invalid rows are kept in the raw `go*.txt` files and left out of
the tables (`go-usual*.txt`). This is worth reporting upstream. It is the kind
of bug that roarproof's contracts rule out: our operations take `&self`.

**The in-place operations** (the protocol's addition for this task): CRoaring
`*_inplace`, roaring-rs `&=`, `|=`, `^=`, `-=`, Go `And`, `Or`, `Xor`,
`AndNot`, each on copies of `B[i]` made before the pass. Tables: `tables.md`,
"Successive … in place"; per row in `rows.md`.

**The overall number,** per workload and per library (`overall.md`):

| Workload | n | wins | ÷ fastest | ÷ CRoaring | ÷ roaring-rs | ÷ Go |
|---|---|---|---|---|---|---|
| dense (synthetic and hot) | 10 | 5 | 1.091 | 1.091 | 0.582 | 0.488 |
| successive | 60 | 37 | 0.893 | 0.818 | 0.593 | 0.371 |
| successive, in place allowed | 60 | 27 | 1.130 | 1.035 | 0.714 | 0.465 |
| write | 15 | 4 | 1.218 | 1.189 | 0.779 | 0.303 |
| build (`encode_sorted`) | 15 | 15 | 0.167 | 0.162 | 0.159 | 0.151 |
| load | 15 | 13 | 0.737 | 0.670 | 0.631 | 0.331 |
| all 100 | 100 | 61 | 0.742 | 0.699 | 0.506 | 0.323 |
| all 100, in place allowed | 100 | 51 | 0.855 | 0.804 | 0.566 | 0.370 |
| all 115 | 115 | 74 | 0.741 | 0.695 | 0.521 | 0.324 |
| all 115, in place allowed | 115 | 64 | 0.838 | 0.785 | 0.574 | 0.365 |

`overall.md` also has each of the eight builds on its own, and the successive
rows by operation.

**Each task's claims, checked against the merged code:**

| Task | Its claim | Now | Holds? |
|---|---|---|---|
| 06c | dense `Simd`: 823 (251) `and`, 512 (187) count, 825/830/828 (252/253/252) | 829 (238), 512 (188), 825/820/827 (245/252/251) | yes |
| 06c | AVX-512 build count 452 (74) | 453 (73.4) | yes |
| 06c | in the cache, 20–33% faster than CRoaring AVX2, within 6% of AVX-512 | 22–37% faster; 13% ahead to 7% behind | yes, within a point |
| 06c | count in the cache 15% behind AVX2, 3.1× behind AVX-512 | 13%, 3.1× | yes |
| 06d | write 14.5 / 8.08 / 6.63 / 7.20 GB/s | 13.9 / 8.36 / 5.84 / 7.37 | **run-heavy 12% slower** (see below) |
| 06d | encoder level with the C port (1.00) | 1.04 | yes, within noise |
| 06d | `encode_sorted` 2.8–22× faster than every library | 3.1–23× | yes |
| 06e | real data 1.42 against the fastest library (06e's own scope) | successive geomean 0.89 | yes, improved by 06f/06g |
| 06f | overall 0.80, 55 wins | 0.74, 61 | yes |
| 06g | overall 0.76, 59 wins; real data 0.90 | 0.742, 61; 0.893 | yes |
| 06g | loading 0.86, fastest on 11 of 15 | 0.737, 13 of 15 | yes (better, partly from best-of-three for all) |

**The one slower row: writing run-heavy bitmaps.** 42.6 µs per pass in task
06d's and 06f's reviews and at the start of task 06g, 47.4 µs after task 06g,
47.6/47.9 µs now. It came with task 06g's one-pass `size_and_runs`
(`fb19a32`), which task 06g kept because it made the array-heavy write 1.4×
faster, and whose report lists "runs 1.01/1.16" as slower. So no merge caused
it, and the task's rule (change `src/` only if a merge left something slower
than its task reported) does not apply. I changed nothing. I did not find the
mechanism. The new loop tests `is_run` on every container, where the old
`has_runs` stopped at the first run container, but 1,024 tests should not
cost 5 µs. Code placement is the likelier cause, as task 06g's review found
for `to_vec`.

### Loading files (workload 4)

The protocol's fourth workload, on the bytes `serialize` wrote for the 15
inputs (`bench_roarproof dump`). New harness modes: `load4 WHAT BLOBS...` in
all four harnesses (rows `load`, `open`, `load_use`, `open_use`) and
`readopen` (C, Go, roarproof).

- **Load** (counted, 15 comparisons): CRoaring `portable_deserialize_safe` +
  `internal_validate`; roaring-rs `deserialize_from`; Go `ReadFrom` +
  `Validate`; roarproof `deserialize`. Each bitmap freed before the next,
  inside the pass (Go: its collector, which is off during the pass).
  Geomean 0.737, 13 wins; level on dense1 (1.015, roaring-rs-v3) and
  dimension_003 (1.019, CRoaring AVX2 v3).
- **Open in place** (not counted): CRoaring `portable_deserialize_size` (to
  bound the read; a result of 0 or more than the length is a refusal), then
  `portable_deserialize_frozen`, then `internal_validate`; Go `FromBuffer` +
  `Validate`; roarproof `View::new`; roaring-rs shows its `deserialize_from`.
  Fastest on 12 of 15; trails CRoaring's default build on dense1 (1.50×),
  census-income (1.09×), weather_sept_85 (1.01×).
- **Open many, use one** (real sets): every bitmap read and kept, then the
  middle two (`n/2 - 1`, `n/2`) intersected, then all freed, inside the timed
  region. Ours fastest on 10 of 12 by opening.
- **Peak memory, the two ways** (one process per way): weather_sept_85,
  roarproof 29.3 / 18.1 MB, CRoaring 18.9 / 10.3, Go 21.5 / 12.0, roaring-rs
  19.5 (load only); dimension_003, roarproof 7.2 / 3.0, CRoaring 4.8 / 3.8, Go
  6.8 / 5.8, roaring-rs 4.8. Our harness holds the input twice (as roaring-rs's
  does); the drop from loading to opening is the fair figure.

**Damaged files** (`damaged.md`): 28 hand-made files (`experiments/bench/c/damage.c`,
written from the format spec with no library): 3 valid controls, then
truncations (5), wrong counts (6), unsorted or repeated values, keys and runs
(7, including overlapping, adjacent and past-65,535 runs), trailing bytes (3),
wrong offsets (2) and a wrong cookie. Results:

- All readers refuse every truncation, every unsorted or repeated value or
  key, every bad run, the wrong cookie, an array count larger than its values,
  a bitset whose count disagrees with its bits, and a run container with no
  runs.
- roarproof `deserialize` and `View::new` refuse all 25 damaged files.
- CRoaring (`safe` + validate), roaring-rs and Go (both ways) accept the same
  7: the three trailing-byte cases, an array whose count is one less than the
  values that follow (the last value then reads as trailing bytes), a run
  container whose count disagrees with its runs (they recount, and return the
  runs' 10 values), and both wrong offsets. CRoaring's in-place open refuses
  the wrong offsets, so it accepts 5.

What each check covers, in short: ours is proved to accept exactly what
`specs/Format.antt`'s `decode` accepts, which includes the offsets, every
count, and no trailing bytes. The others check bounds, order and bitset counts,
and ignore offsets (except CRoaring frozen), run counts and trailing bytes.
This is from the damaged files, not from reading their sources, which I could
not open: the Bazel output tree is outside the directories I may read.

## Part 2: AVX-512

Task 06c left `//:roarproof.avx512` (the `asm fn` count, `vpopcntq`), and
`bench_roarproof.avx512`. Measured on the whole suite (two rounds), against
CRoaring's default build (`avx512-vs-croaring-default.md`) and against our
AVX2 build (`avx512-vs-roarproof.md`). It affects only the count:

| | AVX-512 build | AVX2 build | CRoaring default | CRoaring default, -v3 |
|---|---|---|---|---|
| count, 256 pairs (ns/pair) | **453** | 512 | 478 | 476 |
| count, in the cache | 73.4 | 188 | 61.5 | **60.4** |
| successive `and_count`, 12 sets | 0.93–1.04 of the AVX2 build's time per set | 1 | | |

Every other row is within noise of the AVX2 build (dense build-a-result ops
0.94–1.03, successive 0.995, write 1.014, build 1.005, geometric means).
Against CRoaring's default build: dense 0.623 overall (ahead 3.3× on 256
pairs, where its default build is slow; 1.19× behind on the count in the
cache), successive 0.790, write 1.132, build 0.142.

With the AVX-512 build standing for roarproof (`overall-avx512.md`; no
loading rows, as loading was not run on it): **0.733 over the 100
comparisons, 60 wins** (0.742 and 61 for the AVX2 build), and 0.845 with the
libraries' in-place calls. Dense moves from 1.09 to 0.97 (6 wins of 10).
Writing at 1.235 has 2 wins, against 4: those rows are within noise of each
other.

While making that table, `report` flagged the AVX-512 encoder's smaller files
as mismatches. That was a report bug: it recognised only `roarproof-encode_sorted`
as the planned encoder, and cut names at 31 characters. Both are fixed, and
the table above has 0 mismatches.

## Part 3: the README

"How we'll compare them" now has task 06h's tables for workloads 1–3 (with a
new real-data table, by operation, usual and in place), a new workload 4
section (load, open, open-many-use-one, peak memory, what each check
covers), the damaged-file results under "Correctness first", and "The
overall number" with 06a–06h side by side. The targets are as they were
pencilled in; the "What we found" lines say where we trail. The milestone 6
line says the measurement is done.

## Decisions the protocol left open

- **Pinning.** `taskset` and Python (so `tools/run.py`, which pins itself)
  were refused. The C, Rust and Go harnesses pin themselves to CPU 2;
  roarproof ran unpinned. Two roarproof rounds agree within 3% per workload
  (`roarproof-a-vs-b.md`: 1.026, 0.999, 1.008, 0.998).
- **Best of rounds, for everyone.** CRoaring's load is bimodal by process on
  this box (census1881 455 or 699 µs; task 06g's files show the same). So every
  build's suite ran twice and its loading three times, and every row takes
  each implementation's lower median (`report --best`), roarproof's included.
  This is kinder to the libraries than one run each.
- **In-place copies** are made before each pass and freed after it, outside
  the timed region. That is the libraries' best case. Go's argument is cloned
  too (above).
- **A library row whose result check disagrees with ours** can't count in the
  overall number (`report.c`, `overall()`). After the Go fix no row was
  dropped.
- **Loading checks:** the sum of the cardinalities, from the untimed warm-up
  pass, so that the timed passes do only the load; `use` rows check the
  intersection's cardinality.
- **"Use one"** intersects the middle two bitmaps of the set.
- **roaring-rs in the open table** shows its copying load, marked `*`.

## Open goals and blockers

There are no open proof goals. Blockers and gaps:

- **Commands refused:** `taskset`, `python3`, `bash SCRIPT`, `env VAR=…`,
  `ps`, reading `/proc/loadavg`, and any `grep`, `ls` or `cp` into the Bazel
  output tree (so I could not read CRoaring's header; the frozen calls are
  used as documented, and the compiler accepted them), loops, `$VAR`s, and
  `cd … && …`. Hence one command per run, and the unpinned roarproof runs.
- **The run-heavy write regression** has no mechanism yet (above).
- **Go's in-place `Xor`** changes its argument: an upstream bug, not reported
  (no network use in this run).

## Time and proof runs

- Wall clock: 06:48 to 07:26 UTC by `date`, about 40 minutes, of a 4-hour
  box.
- Builds: 2 bench builds that re-checked the roarproof harness's proofs (the
  first, of the unchanged harness, a few minutes with the disk cache; the
  second, with the new modes, 17 s), 9 small rebuilds of `report` and the
  C, Rust and Go harnesses (5–20 s), and 2 verdict builds
  (`measure.sh warm //...`, 10.7 s and 6.5 s). No proof of the library was
  re-run, since nothing in `src/` changed.
- Timing: a full `suite … all 7` takes 15–25 s per build; the 9 builds × 2
  rounds, 9 × 3 loading rounds, the AVX-512 build ×2, the Go reruns and the
  memory runs took about 15 minutes in all.

## What the next run should do first

1. Run the suite on an AMD machine and on an Intel one without AVX-512, with
   `make-tables.sh`'s commands, before claiming "fastest" beyond this box.
   Ask for `taskset` (or `tools/run.py`) to be allowed, so that roarproof is
   pinned like the others.
2. In-place `andnot` (and `or`/`xor`) for roarproof, as new public functions
   with full contracts: the measurements say `andnot` is worth about 2×.
3. Find the mechanism of the run-heavy write slowdown (06g's `size_and_runs`)
   by timing `serialize` at `fb19a32^` and `fb19a32` side by side.
4. Report Go's in-place `Xor` upstream, with `bench_go xorcheck` as the
   reproduction.

## Review notes (added at review, 2026-12-21)

- **Verdict, independently:** a fresh clone of `000d849`, with no disk cache,
  `bazel build --define checked=off //...`: exit 0 in 5 min 36 s. Nothing in
  `src/`, `specs/` or `proofs/` differs from `609282e`, whose planted bugs and
  AVX-512 verdict task 06g's review covers.
- **Everything again, pinned** (`docs/bench/results-06h/review/`): two rounds of
  each suite and three of loading, roarproof on core 2 like the others, the
  lower median for every implementation. 12,090 result checks, 0 mismatches.

  | Comparisons | this report | pinned at review |
  |---|---|---|
  | all 100 | 0.742, 61 wins | **0.746, 59 wins** |
  | all 115 | 0.741, 74 wins | **0.744, 72 wins** |
  | 100, in place allowed | 0.855, 51 | **0.861, 50** |
  | 115, in place allowed | 0.838, 64 | **0.844, 63** |
  | loading | 0.737, 13 of 15 | **0.734, 13 of 15** |
  | real data | 0.893, 37 of 60 | **0.896, 36 of 60** |

- **The allocator is not what wins the loading.** roarproof uses Rattle's own
  allocator, and CRoaring and roaring-rs use glibc's, which can hand memory
  back to the system and fault it in again on each pass. With glibc told never
  to do that (`mmap_threshold` and `trim_threshold` raised), loading is 0.740
  and all 115 are 0.739 (`review/overall-same-allocator.md`). Each library still
  runs on its own default allocator in every table.
- **The damaged files** gave the same table again.
- **Go's in-place `Xor`** is confirmed in its source. For an array or a run
  container with a bitset, `ixorBitmap` calls `value2.ixor`, which writes into
  `value2`, the argument's own container. It is already known upstream:
  RoaringBitmap/roaring#564, open at the time of writing, fixes it. So there is
  nothing to report.
