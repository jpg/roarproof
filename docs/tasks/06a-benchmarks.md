# Task 06a: benchmarks and cross-reading tests

Time box: 6 hours. Report: `docs/reports/06a-benchmarks.md`.

Start from `main` with task 05 merged. This is the first of three tasks for
milestone 6. Read "How fast could it be?" in `README.md` first: it makes
predictions, and this task builds what tests them. Task 06b then writes the
direct encoder, and task 06c the dense kernels.

## Read first

1. `docs/bench/PROTOCOL.md`: the implementations and their pins, the machine
   and method, the inputs, the exact workloads and the measures. Follow it, and
   record in the report anything that you had to decide where it is silent.
   `README.md`, "How fast could it be?", has the tables to fill in and the
   pencilled-in targets.
2. The reading list in `CLAUDE.md`, and the `rattle` skill.
3. The reports of tasks 03, 04 and 05, above all their lists of what milestone
   6 should make faster.

## Rules

- **No contract changes.** Speed work replaces bodies and adds private
  helpers. The contract of every existing public function stays exactly as it
  is: `git diff main -- src` shows no changed `ensures`, `requires`, `ghost` or
  `#[total]` line on an existing `pub fn` or type. So every proof above a
  changed function still holds, and the build says so. New public functions
  are allowed when the harness needs them, with full contracts.
- The other rules of tasks 03 to 05 hold: the spec's definitions are fixed,
  `bazel build //...` exits 0 at every commit, never `unproved`,
  `proved = False` or `axioms`.
- **Third-party code and data come through Bazel,** pinned by hash in
  `MODULE.bazel` (`http_archive` with `sha256` or `integrity`), not committed.
  Record each one's licence in the report. Harnesses live under
  `experiments/`.
- **Measure fairly.** Single-threaded, on the dev box with nothing else
  running, at least five runs, the median. Match input checks and compression
  settings across libraries (for example, `run_optimize` on or off on every
  side). The box is an `m7i.2xlarge`, which has AVX-512: build CRoaring both
  with its defaults and with AVX-512 turned off, and report both, since Rattle
  targets AVX2.

## Part 1: the libraries

- **CRoaring**, its latest release, pinned, built by Bazel as a `cc_library`
  from its amalgamated `roaring.c` and `roaring.h`, with `-c opt`.
- **roaring-rs** and **Roaring for Go**, if Bazel can fetch a Rust and a Go
  toolchain (`rules_rust`, `rules_go`) in reasonable time. If one can't, say
  why and go on without it.
- **Ours**, as `rattle_binary` targets with `o3 = True`.

## Part 2: the three workloads

The README names three; time each separately. Report time, number of
allocations (where a library lets you count them; CRoaring has memory hooks)
and output bytes.

1. **Dense intersections:** `and` (and its cardinality) of pairs of bitmaps
   whose containers are mostly bitsets.
2. **Writing an existing bitmap:** `serialize` to the portable format, for
   bitmaps made mostly of bitsets, of arrays, and of runs.
3. **Building an index:** from a sorted list of distinct IDs to portable
   bytes, with each library's bulk builder and writer (CRoaring
   `roaring_bitmap_of_ptr` or `add_many`, then `run_optimize`, then
   `portable_serialize`; roaring-rs `from_sorted_iter`, `optimize`,
   `serialize_into`; Go `AddMany`, `RunOptimize`, `WriteTo`). Ours, for now, is
   `from_slice` then `serialize`; task 06b adds the direct encoder.

**Data:** synthetic sparse, dense and run-heavy sets from a seeded generator,
and the real-data sets from `RoaringBitmap/real-roaring-datasets`, pinned:
at least `census1881`, `census-income`, `weather_sept_85`, `wikileaks-noquotes`
and `uscensus2000`.

The result is a table per workload: time, allocations and bytes, for each
library and data set, and our ratio to the fastest.

## Part 3: cross-reading, randomized

A seeded generator makes random bitmaps (sparse, dense and made of runs) and
random sequences of `insert`, `remove` and the four operations. Every library
runs each sequence and serializes each result, and every library reads every
other library's bytes and must get the same values. Run at least 10,000
sequences; give the seed; report every mismatch with the smallest case you can
find. Our code is proved against our spec, so a mismatch would mean that the
spec disagrees with a mainstream library: report it at once.

## Part 3b: `and_len`

The other libraries can count an intersection without building it, so give
roarproof the same: `RoaringBitmap::and_len(&self, other: &RoaringBitmap) ->
u64`, with `result ≡ length (specs.and (specs.bitmap_values self.now)
(specs.bitmap_values other.now))`, allocating nothing. Per pair of containers:
`count_ones` of the ANDed words for two bitsets, the count of the array's
values that the other side contains for an array, and a counting merge
otherwise. It is the one new public function this task adds, with a full
contract.

## Part 4: remove the placeholders

The earlier tasks chose simple algorithms on purpose, and some would dominate
the tables (task 03: conversions that try all 65,536 positions, linear
searches, recounting runs). Replace the ones that the tables show to matter,
with contracts unchanged, and give each one's time before and after, and its
proof cost. Leave anything that the README's two big ideas (the direct encoder
and the dense kernels) cover to tasks 06b and 06c.

## The report must also answer

- The tables, before and after Part 4, with the exact commands and the hashes
  of the pinned inputs.
- The result of the cross-reading tests: how many sequences, the seed, any
  mismatch.
- Where we are slower than the fastest library, by how much, and why.
- What tasks 06b and 06c should know before they start.
