# Task 06: speed, measured against CRoaring

Time box: 6 hours. Report: `docs/reports/06-speed.md`.

Start from `main` with task 05 merged. This is milestone 6 in `README.md`. Its
goal: "speed comparable to CRoaring, checked with randomized tests and
benchmarks that use the portable format as common ground."

## Read first

1. The reading list in `CLAUDE.md`, and the `rattle` skill.
2. The reports of tasks 03, 04 and 05, above all their lists of what milestone
   6 should make faster.
3. `../rattle/rattle/docs/GUIDE.md`, "SIMD", and `REFERENCE.md`, "Vectors",
   before you write any `Simd` code.

## Rules

- **No contract changes.** Speed work replaces bodies and adds private
  helpers. The contract of every existing public function stays exactly as it
  is: `git diff main -- src` shows no changed `ensures`, `requires`, `ghost` or
  `#[total]` line on an existing `pub fn` or type. So every proof above the
  changed function still holds, and the build says so.
- The other rules of tasks 03 to 05 hold: the spec's definitions are fixed,
  `bazel build //...` exits 0 at every commit, never `unproved`,
  `proved = False` or `axioms`.
- **Third-party code and data come through Bazel**, pinned by hash in
  `MODULE.bazel` (`http_archive` with `sha256` or `integrity`), not committed
  to the repository. Record each one's licence in the report. The benchmark and
  test harnesses live under `experiments/`.
- **Measure before you change anything,** and after each change. Run each
  measurement at least five times and give the median. Benchmarks are
  single-threaded, on the dev box, with nothing else running.

## Part 1: the harness, and a baseline

- **Data:** the standard real-data sets from
  `RoaringBitmap/real-roaring-datasets`, pinned to one commit: at least
  `census1881`, `census-income`, `weather_sept_85`, `wikileaks-noquotes` and
  `uscensus2000`. Each is a set of files of sorted integers, one bitmap per
  file.
- **CRoaring:** its latest release, pinned, built by Bazel as a `cc_library`
  (its amalgamated `roaring.c` and `roaring.h` are enough), with a small C
  benchmark as a `cc_binary`, built with `-c opt`.
- **Ours:** a `rattle_binary` with `o3 = True` that runs the same workload.
- **The workload,** for each data set: build every bitmap from its sorted
  values; `and`, `or`, `xor` and `andnot` of each bitmap with the next one;
  `contains` of a fixed list of values; `len`; `serialize` and `deserialize`
  of every bitmap.
- **Common ground:** CRoaring serializes every bitmap to the portable format;
  our `deserialize` reads each one and must give the same values; our
  `serialize` output must be readable by CRoaring and give the same values.
  Any disagreement is a finding to report at once: our code is proved against
  our spec, so it would mean the spec disagrees with CRoaring.
- **The result:** a table of time per operation and data set, for both, and
  the ratio. That table is the baseline.

## Part 2: randomized differential tests

A seeded generator (in the C harness is fine) makes random bitmaps (sparse,
dense, and made of runs) and random sequences of `insert`, `remove` and the
four operations. Both libraries run each sequence, and the harness compares
the values of every result. Run at least 10,000 sequences, give the seed, and
report every mismatch with the smallest case you can find.

## Part 3: the big wins

Take the rows with the worst ratio first. The candidates that earlier reports
listed include:

- binary search in `ArrayStore` (the library's `binary_search` has a `finds`
  clause) and on run starts in `RunStore`;
- a kept count in `RunStore`, as the bitset has;
- conversions that walk words and runs instead of trying all 65,536 values,
  and an `optimize` that counts runs directly;
- fast paths for the container pairs that task 04 left on its generic path;
- in-place variants where the benchmark shows that allocation dominates.

For each change: the measurement before and after, the proof work it took,
and whether it was worth it. Stop a change that would need a contract change:
note it instead.

## Part 4, only if a kernel dominates: SIMD

If, after Part 3, one tight loop (for example, the bitset word loop, or the
array merge) dominates a row that is still far from CRoaring, try Rattle's
portable `Simd<T, N>`: its operators need no proofs, and each operation has a
per-lane contract. Leave `asm fn` kernels for a later task, and say whether
one would be worth it.

## Not in this task

Contract changes and new public API; the 64-bit extension.

## The report must also answer

- The baseline table and the final table, with the exact commands that
  produced them, and the hashes of the pinned inputs.
- The result of the differential tests: how many sequences, the seed, and any
  mismatch.
- Each speed change: before, after, proof cost, verdict.
- Where we are still slower than CRoaring, by how much, and why.
- What the next speed task should do first.
