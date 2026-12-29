# Benchmark protocol

How task 06a and later speed tasks measure roarproof against the other Roaring
implementations, so that every number in [the results](RESULTS.md) comes
from the same procedure. Where this protocol is silent, decide,
and record the decision in the run's report.

## What we compare

| Implementation | Pinned at | Build |
|---|---|---|
| roarproof | the commit under test; compiler `3237c1496`, SHA-256 `f33002fb…47e0` | `rattle_binary` with `o3 = True` |
| CRoaring | `v5.8.3` (commit `8620b85`), amalgamation `roaring.c` `sha256:ba52f78b8141e29f96920252310dfaabc8fd88c60ac5ec75b1d1f4658450006b`, `roaring.h` `sha256:4bf6ebf9b1accf0e8b10577eb4fb87b8bf7b1617cd678829082b9527f4204d99` (release assets) | `cc_library` with `-O3`, twice: its defaults (it picks AVX-512 at run time on this CPU), and with AVX-512 turned off by its own switch, which the harness finds and records |
| roaring-rs | `0.12.0` from crates.io, `.crate` SHA-256 `eccfaa25083dbde9444486adda410c9cd23565d7f54a2df916c0bdf4bee44931` | `rules_rust` (already in Rattle's dependency graph), release profile, default features. Its SIMD comes from `fearless_simd`, which it always uses: record the level it picks |
| [Goaring](https://github.com/jpg/goaring) | `github.com/jpg/goaring v1.0.0`, `h1:BsIfYfvXotMTkxRYLh4hP/09sBfvFbJRL+cbOzyw6WM=` | `rules_go` with Go 1.27.5, default build. It picks its AVX2 and AVX-512 kernels at run time |
| [RoaringBitmap/roaring](https://github.com/RoaringBitmap/roaring) (`go` in the raw rows) | `github.com/RoaringBitmap/roaring/v2 v2.37.0`, `h1:nW9ZXV6NRHVPHeUvUgM3rmbPN/WclO0OsJPe/0FXD1s=` | `rules_go` with Go 1.27.5, default build |
| our two-pass encoder, in C | the commit under test | `-O3`, the same flags as CRoaring's AVX2 build |

**The versions move.** Each round of measurements uses the latest release of every
library on that day, for all of them at once, and never mixes rounds. Until task
06h they were CRoaring v5.7.1 and RoaringBitmap/roaring v2.34.0, built with Go
1.24.4. Goaring joined on 2026-12-29. Its author also wrote roarproof, so it gets
no special treatment: the workloads and what counts are the ones that task 06h
used, and what only Goaring can do is reported without being counted.

If a toolchain can't be fetched through Bazel in reasonable time, leave that
implementation out and say why.

**The same processor level, from task 06b on.** Rattle compiles all of
roarproof for x86-64-v3 (AVX2, BMI2, `popcnt`), while the builds above compile
CRoaring's and roaring-rs's general code for baseline x86-64 and choose only
their SIMD kernels at run time. So also build each library for x86-64-v3:
CRoaring with `-march=x86-64-v3` (keeping its two builds), roaring-rs with
`-C target-cpu=x86-64-v3`, and the two Go libraries with `GOAMD64=v3`: the `_v3` targets in
`experiments/bench`, which name themselves with `-v3`. Report both, and count
each library's faster build as the one to beat.

## Machine and method

- **Box:** the dev box (`m7i.2xlarge`), with the run launched `EXCLUSIVE=1`, so
  nothing else runs. Record the CPU model (`/proc/cpuinfo`) and kernel.
- **Run the binaries directly** from `bazel-bin/`, never through `bazel run`,
  pinned to one core with `taskset -c 2`.
- **Rounds:** `experiments/bench/tools/round.sh` runs every build once a round,
  each in its own process, for five rounds that start with different builds. Each
  row takes each build's lowest median over the rounds (`report --best`), because
  CRoaring's loading moves by up to 1.5× from one process to the next.
- **Inputs are loaded first,** into memory, outside the timed region.
- **Timer:** each language's monotonic clock, around the measured loop only:
  `clock_gettime(CLOCK_MONOTONIC)`, Rust `Instant`, Go `time.Now`, Rattle
  `std::time::Instant`.
- **Repeats:** one untimed warm-up pass, then at least five timed passes.
  Report the median, with the minimum and maximum.
- **Results are used:** each operation's result is checked (its length or a
  checksum) after timing, so that no compiler can drop the work.
- **Matched settings:** every library applies its run optimization
  (`run_optimize`, `optimize`, `RunOptimize`), since our encoder always
  considers runs. Goaring has no such call, because it always picks the smallest
  container. Trusted input is compared only with trusted input.

## Inputs

All implementations read the same files: sorted, distinct IDs as little-endian
`u32`, made once by one seeded generator, with the seed and the files'
SHA-256 in the report.

- **Synthetic** (defaults; record any change):
  - *sparse:* 10,000,000 IDs uniform in `[0, 2^32)`, about 150 per block, so
    array containers;
  - *dense:* two independent sets (seeds 1 and 2), each holding every position
    of 256 blocks (`[0, 2^24)`) with probability 1/2, so bitset containers;
  - *run-heavy:* alternating runs and gaps of uniform length 1 to 1,000 over
    `[0, 2^26)` (1,024 blocks, about 33 million IDs), so run containers.
- **Real:** the standard sets from `RoaringBitmap/real-roaring-datasets` at
  commit `929d8088817840f43ffaa8592b49373b5a2d43b2`, fetched at benchmark time
  and never committed (the repository has no licence file). Each zip holds one
  text file of sorted IDs per bitmap. The twelve sets: `census-income`,
  `census1881`, `dimension_003`, `dimension_008`, `dimension_033`,
  `uscensus2000`, `weather_sept_85`, `wikileaks-noquotes`, and the `_srt`
  versions of `census-income`, `census1881`, `weather_sept_85` and
  `wikileaks-noquotes` (rows sorted, so more runs). These are the sets of the
  Roaring papers and of CRoaring's own real-data benchmark, so our numbers can
  be set beside published ones.

## Workloads

**1. Dense intersections**
- *Synthetic:* `and`, `and` count, `or`, `xor` and `andnot` of the two dense
  sets, each as a whole-bitmap operation. Time per operation, divided by the
  number of container pairs (256): nanoseconds per pair.
- *Real data:* the classic "successive" operations, `op(B[i], B[i+1])` for
  every `i`, per set. Time per pass. The real sets mix all three container
  kinds, so this row is broader than "dense": label it so.
- *Counts:* the libraries' count-only calls (`roaring_bitmap_and_cardinality`,
  `intersection_len`, Goaring's `AndCount`, RoaringBitmap/roaring's
  `AndCardinality`), and roarproof's `and_len`, which task
  06a adds: it counts without building the result.
- *In place (in task 06h):* the same successive operations through each
  library's in-place call: CRoaring's `roaring_bitmap_and_inplace`,
  `_or_inplace`, `_xor_inplace` and `_andnot_inplace`; roaring-rs's `&=`, `|=`,
  `^=` and `-=`; RoaringBitmap/roaring's `And`, `Or`, `Xor` and `AndNot` methods;
  and Goaring's functions with the first operand as the destination. Each pass
  works on copies of the inputs, made before it and outside the timed region.
  roarproof has no in-place calls, so its usual time stands beside these.
  Goaring can also write a result over an earlier one, and keep both operands. No
  other library here can, so those rows are reported and **not** counted.

**2. Writing an existing bitmap**
- Bitmaps are built (and run-optimized) before timing. The timed part:
  compute the size, allocate a new buffer, write the portable bytes, for every
  bitmap of the input. CRoaring `portable_size_in_bytes` and
  `portable_serialize`; roaring-rs `serialized_size` and `serialize_into`; Goaring
  `MarshalBinary`; RoaringBitmap/roaring `ToBytes`; roarproof `serialized_size` and `serialize`.
- Inputs: sparse (array-heavy), dense (bitset-heavy), run-heavy, and the real
  sets. Measure: output bytes divided by time, in GB/s.
- Reference: `memcpy` of the same total number of bytes, in the C harness.

**3. Building an index**
- Input: one sorted, distinct `u32` array. Output: its portable bytes. Timed:
  everything from the array to the bytes.
  - CRoaring: `roaring_bitmap_of_ptr`, then `run_optimize`, then size and
    `portable_serialize`.
  - roaring-rs: `from_sorted_iter`, `optimize`, `serialize_into`.
  - Goaring: `AppendSorted`, which checks the order and writes the file without
    making a bitmap. `FromSorted` then `MarshalBinary` is reported in a row of
    its own, and **not** counted: every library is counted by one way to build.
  - RoaringBitmap/roaring: `AddMany`, `RunOptimize`, `ToBytes`.
  - roarproof: `encode_sorted`, `encode_sorted_checked`, and `from_slice`
    then `run_optimize` then `serialize`.
  - The C port of our encoder.
- Inputs: sparse, dense (one of the two sets), run-heavy, and every bitmap of
  the real sets.
- Measures: nanoseconds per ID; output bytes, and their excess over the
  smallest output for the same input; allocations; peak resident memory.

**4. Loading a file** (from task 06h)
- Input: the bytes that `serialize` wrote for each of the fifteen inputs of
  workload 2, in memory. The bytes are treated as untrusted, so every
  implementation must check them. Timed: from the bytes to something that
  answers queries, for every bitmap of the input.
- **Load,** which checks the bytes and copies them into a bitmap that owns its
  data. The same work for all, so its fifteen comparisons count towards the
  overall number, which is then over 115.
  - CRoaring: `roaring_bitmap_portable_deserialize_safe`, then
    `roaring_bitmap_internal_validate`.
  - roaring-rs: `deserialize_from`, which checks.
  - Goaring: `UnmarshalBinary`, which checks.
  - RoaringBitmap/roaring: `ReadFrom`, then `Validate`.
  - roarproof: `deserialize`.
  - Each bitmap is freed before the next is read, inside the timed pass. The two
    Go libraries leave that to Go's collector.
- **Open in place,** which checks the bytes and copies no container. Reported in
  a table of its own and **not** counted, because one library can't do it and
  the others differ in what they hand back.
  - CRoaring: `roaring_bitmap_portable_deserialize_size` to bound the read, then
    `roaring_bitmap_portable_deserialize_frozen` and
    `roaring_bitmap_internal_validate`. Its header warns that the frozen call
    alone can overflow on bad bytes.
  - Goaring: `Open`, which checks.
  - RoaringBitmap/roaring: `FromBuffer`, then `Validate`.
  - roaring-rs has no such call: show its `deserialize_from`.
  - roarproof: `View::new`.
- **Open many, use one:** open every bitmap of a real set, then intersect two of
  them. This is what an index does. Both ways, for every library that has both.
- Say exactly what each check covers. They differ: the ascending order of arrays
  and runs, the counts, the offsets, and trailing bytes.
- Measures: time, and peak resident memory for the two ways.

## Measures

- **Time:** as each workload says.
- **Output bytes:** the length of the portable output.
- **Allocations,** in the timed region:
  - CRoaring: counting wrappers installed with `roaring_init_memory_hook`;
  - roaring-rs: a counting `#[global_allocator]`;
  - the Go libraries: the change in `runtime.MemStats.Mallocs`, with the collector
    off (`debug.SetGCPercent(-1)`);
  - roarproof: Rattle's allocator is its own (not `malloc`) and has no hook,
    so report "n/a", and state the allocations that the code makes by design
    (for `encode_sorted`: one buffer, sized in the first pass).
- **Go's collector** is off in every timed pass and runs between passes, for both
  Go libraries. That leaves out a cost that a Go program pays, while C and Rust
  free their results inside the pass. So `BENCH_GC=1` repeats a round with the
  collector on, and the results give that figure beside the main one.
- **Peak resident memory:** `ru_maxrss` from `getrusage` after the workload,
  for every implementation, as a check that applies to all of them.

## Correctness, before any timing counts

- A seeded generator writes scripts of random operations (`insert`, `remove`,
  and `and`, `or`, `xor`, `andnot` between bitmaps of a small pool) on sparse,
  dense and run-heavy bitmaps.
- Every implementation runs every script and writes each result as portable
  bytes. Then every implementation reads every other one's bytes and writes the
  values as a `u32` file, and `cmp` compares them.
- At least 10,000 scripts; the seed goes in the report. Also the two official
  files from `RoaringFormatSpec/testdata`, read by every implementation.
- One mismatch stops the timings until it is understood.

## Reporting

The tables in [the results](RESULTS.md), filled in: the medians, then a line per table on the
minimum and maximum, the CPU model, the seed and the input hashes. Targets stay
as they were pencilled in; the "What we found" lines are written last.

**The overall number,** from task 06d on: over every comparison, the geometric
mean of roarproof's median time divided by the fastest library's, counting
each build of each library, x86-64-v3 builds included, as a library. Give it
per workload too, and divided by each library's time. For writing, divide
times, not GB/s. A second number takes, for the successive operations, each
library's faster call, usual or in place.
