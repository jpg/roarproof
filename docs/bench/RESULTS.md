# Benchmark results

Every table behind the figures in the [README](../../README.md), timed on
29 December 2026, when [Goaring](https://github.com/jpg/goaring) joined the
benchmark. Every library was timed again with it, at its newest release, on one
machine and in the same five rounds. The figures from before that are in
[task 06h's results](results-06h/README.md), and
[the end of this page](#the-overall-number) compares the two.

**Goaring is ours too.** The person who made roarproof also wrote Goaring, a Go
library, and tuned it on the same real data sets. It gets no special treatment
here: the workloads and the rules are the ones that the other libraries were
timed by before it existed, and what it loses is listed with what it wins.

## The setup

- **Machine:** one core of an AWS `m7i.2xlarge` (@@CPU@@), Amazon
  Linux 2023, kernel @@KERNEL@@. It has AVX-512, which Rattle doesn't target by
  default, so CRoaring is measured twice: built for AVX2 only, and with its
  defaults (AVX-512 picked at run time). roaring-rs and Goaring pick their
  kernels at run time too. Rattle compiles roarproof for x86-64-v3, so every
  library is also built for x86-64-v3, and each library's faster build is the
  one to beat.
- **Implementations,** each pinned by version and hash, and each the newest
  release on the day:

  | Implementation | Version | Checked by |
  |---|---|---|
  | roarproof (Rattle, `o3`) | this repository, the same library code as in task 06h (Rattle `3237c1496`) | machine-checked proofs |
  | [CRoaring](https://github.com/RoaringBitmap/CRoaring), AVX2 build and default build, each also for x86-64-v3 | v5.8.3 | its tests |
  | [roaring-rs](https://github.com/RoaringBitmap/roaring-rs), default and x86-64-v3 | 0.12.0 | its tests |
  | [Goaring](https://github.com/jpg/goaring), default and `GOAMD64=v3` | v1.0.0 | its tests |
  | Legacy Go, the library at [RoaringBitmap/roaring](https://github.com/RoaringBitmap/roaring), default and `GOAMD64=v3` | v2.37.0 | its tests |
  | our two-pass encoder, ported to C | this repository | none: it isolates the design |

  Both Go libraries are compiled with Go 1.27.5.
- **Data:** synthetic sparse, dense and run-heavy sets from a seeded
  generator, and the twelve standard [real-data sets](https://github.com/RoaringBitmap/real-roaring-datasets)
  of the Roaring papers and of CRoaring's own benchmark: `census-income`,
  `census1881`, `dimension_003`, `dimension_008`, `dimension_033`,
  `uscensus2000`, `weather_sept_85`, `wikileaks-noquotes`, and the sorted
  (`_srt`), run-heavy versions of four of them.
- **Method:** each workload timed on its own, single-threaded and pinned to one
  core, seven passes at a time. Every build ran five times, each time in a
  process of its own and in a changing order, and each figure is the lowest of a
  build's five medians. Input checks and compression settings are matched across
  libraries: the same `run_optimize` setting everywhere, and trusted input
  compared only with trusted input. Go's garbage collector is off in the timed
  passes, [for both Go libraries](#memory-managers).
- **What we report:** time, allocations and output bytes. The exact procedure,
  with every pin and hash, is in [the benchmark protocol](PROTOCOL.md).

## Do the libraries agree?

Each library reads every other library's output, for the same random sequences
of operations. A mismatch would mean that our specification disagrees with a
mainstream implementation. There were none.

| Writer ↓ / reader → | roarproof | CRoaring | roaring-rs | Goaring | Legacy Go |
|---|---|---|---|---|---|
| roarproof | proved (milestone 5); 0 | 0 | 0 | 0 | 0 |
| CRoaring | 0 | — | 0 | 0 | 0 |
| roaring-rs | 0 | 0 | — | 0 | 0 |
| Goaring | 0 | 0 | 0 | — | 0 |
| Legacy Go | 0 | 0 | 0 | 0 | — |

Each cell: mismatches out of 30,000 sequences (10,000 with seed 20261220 and
20,000 with seed 1), or 120,000 result bitmaps, at the versions above
([the output](results-goaring/cross-reading.txt)). We also read the two
[official test files](https://github.com/RoaringBitmap/RoaringFormatSpec/tree/master/testdata)
and write them back byte for byte: all five do. How the check works is in
[the task 06a report](../reports/06a-benchmarks.md#cross-reading-part-3).

## Damaged files

Every library's checked reader was fed the same 28 files,
25 of them damaged ([the list](results-goaring/damaged.md)). All of
them refuse truncated files, unsorted or repeated values and keys, and runs
that overlap, touch or run past 65,535. roarproof's `deserialize` and
`View::new` refuse all 25, and so do Goaring's `UnmarshalBinary` and `Open`.
Each of the readers of CRoaring, roaring-rs and the legacy Go library accepts 7
of them (5 for CRoaring's in-place open): trailing bytes after a valid bitmap
(three cases), a run container whose count disagrees with its runs (they
recount), an array whose count is one less than the values that follow (the last
value is read as trailing bytes), and a wrong offset header (two cases; of these
readers, only CRoaring's in-place open refuses them).

## 1. Dense intersections

Pairs of bitsets (1,024 words each), synthetic and from the real data.
Nanoseconds per pair of containers:

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, scalar (task 06c's baseline) | 760 (444) | 474 (235) | 760 (444) | 762 (445) | 764 (490) |
| **roarproof, `Simd`** | **829** (**238**) | 512 (188) | **825** (245) | **820** (252) | **827** (251) |
| roarproof, `asm fn` (AVX-512 build) | 831 (246) | **453** (73.4) | 826 (238) | 824 (238) | 831 (240) |
| CRoaring, AVX2 build | 965 (377) | 524 (167) | 886 (321) | 886 (323) | 886 (321) |
| CRoaring, default build (AVX-512) | 2,779 (274) | 478 (61.5) | 2,703 (**236**) | 2,701 (240) | 2,693 (**235**) |
| CRoaring, default build, x86-64-v3 | 2,765 (272) | 476 (**60.4**) | 2,691 (238) | 2,683 (**236**) | 2,681 (238) |
| roaring-rs | 2,669 (778) | 694 (689) | 2,671 (779) | 2,667 (777) | 2,660 (777) |
| roaring-rs, x86-64-v3 | 2,265 (338) | 488 (215) | 2,267 (341) | 2,269 (340) | 2,271 (338) |
| Roaring for Go | 1,544 (1,089) | 487 (65.7) | 1,335 (1,066) | 1,561 (1,086) | 1,555 (1,079) |

Each cell gives two figures:

- **Outside the parentheses:** 256 pairs from two synthetic sets of
  `[0, 2^24)` with p = 1/2, 2 MiB each. This workload is bound by memory.
- **In parentheses:** one pair, which stays in the cache, so it compares the
  kernels.

Task 06h's figures (the scalar row is task 06c's), each the median of 7
passes, the better of two runs; the minimum and maximum are in
[`docs/bench/results-06h/tables.md`](results-06h/tables.md).
CRoaring's AVX2 build for x86-64-v3 and Go's `GOAMD64=v3` build are within 1%
of the rows shown. No AVX2 `asm fn` was written: `Simd` already beats
CRoaring's AVX2 build wherever a result is built.

**Real data, successive operations** (`op(B[i], B[i+1])` over each of the 12
sets, all container kinds). Our time over the fastest library build's,
geometric mean over the 12 sets, and the sets where we are faster:

| Operation | ÷ fastest library | faster on | ÷ fastest, the libraries' in-place call allowed | faster on |
|---|---|---|---|---|
| `and` | 0.87 | 7 of 12 | 0.90 | 7 of 12 |
| `and` count | 1.13 | 6 of 12 | 1.13 | 6 of 12 |
| `or` | 0.86 | 8 of 12 | 1.04 | 7 of 12 |
| `xor` | 0.82 | 7 of 12 | 0.96 | 7 of 12 |
| `andnot` | 0.81 | 9 of 12 | 1.82 | 0 of 12 |
| all 60 | **0.89** | 37 of 60 | 1.13 | 27 of 60 |

The in-place calls are CRoaring's `*_inplace`, roaring-rs's `&=`, `|=`, `^=`
and `-=`, and Go's `And`, `Or`, `Xor` and `AndNot` methods, each on a copy
made outside the timed region. roarproof has no in-place calls, so its usual
time stands beside them. Every set and operation is in
[`docs/bench/results-06h/rows.md`](results-06h/rows.md).

The count column uses each library's count-only call; ours is `and_len`,
which counts without building the result.

**Targets, set before measuring:**

- Within 10% of CRoaring's AVX2 build on every column, with every kernel
  proved against the same contract as the scalar loop.
- Within 10% of CRoaring's default (AVX-512) build on every column, with an
  AVX-512 kernel using `vpopcntq`. Rattle's x86 model has it, but the kernel's
  verdict holds only on processors that have it, so this is a separate build of
  roarproof. CRoaring instead picks its kernel at run time.

**What we found** (task 06h, on the final code; task 06c built the kernels):

- **Building a result in the cache** (`and`, `or`, `xor`, `andnot`): 22–37%
  faster than CRoaring's AVX2 build. Against its AVX-512 build we are 13%
  faster on `and` and 4–7% behind on the other three.
- **Counting in the cache** is where we trail most: 13% behind CRoaring's AVX2
  build and 3.1× behind its AVX-512 one (188 against 60 ns). Our AVX-512 build
  counts in 73 ns, 1.2× behind.
- **On 256 pairs,** a workload bound by memory, we lead every library build on
  the four operations that build a result, by 7–14%. We are 8% behind on the
  count, and our AVX-512 build is 5% ahead there. The `Simd` kernels are still
  8–9% *slower* on 256 pairs than the scalar loops they replaced. Task 06f
  [found why](../reports/06f-run-and-mixed-kernels.md#the-06c-loose-end): the
  count waits on eight vectors of loads at a time, which costs more when they
  come from memory.
- **The targets:** the AVX2 target is met on every column but the count in the
  cache (13% behind). The AVX-512 target is met on every column but the count
  in the cache (1.2× behind).
- **On real data,** against the libraries' usual calls, we are ahead of the
  fastest library build on four of the five operations, and 11% ahead over
  all 60 (0.89). We trail where the sets mix big arrays and bitsets:
  census-income (1.4–2.6×) and weather_sept_85 (1.5–3.0×), and by 1.1–1.3× on
  census-income_srt. We lead on the sets of many small bitmaps (dimension_*,
  uscensus2000), on wikileaks-noquotes and on census1881_srt. Against the
  libraries' in-place calls we are faster on no set for `andnot` (1.8× behind
  on average): taking values out of a copy you own is cheaper than building a
  new result.
- **On census1881, much of CRoaring's time is the allocator's.** In `or`, `xor`
  and `andnot` there, the harness makes a result and frees it, and the freed
  memory is at the end of the heap. glibc gives it back to the system, which has
  to supply it again, page by page, for the next result. With glibc told to keep
  its memory, CRoaring takes about 0.6 times as long (0.56, 0.56 and 0.64,
  [measured](../reports/census1881-allocator.md) on another Intel machine
  with the same harness). So
  where our figures say that roarproof is 2.9–3.8× faster than CRoaring, about
  2× is due to the libraries. The table compares us with the fastest library,
  which is roaring-rs on these three rows and also runs on glibc's allocator.
  We haven't measured how much it gains. Over all the comparisons,
  [the change is small](#the-overall-number).

## 2. Writing an existing bitmap

`serialize` to the portable format. Output gigabytes per second:

| Implementation | bitset-heavy | array-heavy | run-heavy | real data |
|---|---|---|---|---|
| roarproof | 13.9 | 8.36 | 5.84 | 7.37 |
| CRoaring (AVX2 build / default build) | **16.3** / 16.1 | 8.34 / 8.33 | 11.6 / 11.5 | **7.86** / 7.62 |
| CRoaring, AVX2 build, x86-64-v3 | 16.2 | 8.43 | **12.6** | 7.77 |
| roaring-rs (default / x86-64-v3) | 15.1 / 15.1 | 9.10 / **9.17** | 2.45 / 2.76 | 6.07 / 6.14 |
| Roaring for Go | 3.53 | 2.18 | 1.33 | 2.55 |
| `memcpy` of the same bytes | 17.5 | 16.7 | 51.2 | 14.4 |

Task 06h's figures, the median of 7 passes, the better of two runs. Before
task 06d roarproof wrote 1.1, 2.4, 1.3 and 1.5. The other x86-64-v3 builds are
within 2% of their rows.

**Target, set before measuring:** within 10% of `memcpy` on bitset-heavy bitmaps, and within 10% of
the fastest library on the others.

**What we found** (task 06h; tasks 06d and 06g wrote the code):

- **Writing takes 1.22× the fastest library build's time** (geometric mean over
  the 15 inputs, from 3.7× before task 06d). We are faster on 4 of the 15:
  dimension_003 (0.81), dimension_008 (0.77), dimension_033 (0.97) and
  wikileaks-noquotes_srt (0.99), which hold many small bitmaps.
- **The target is met on arrays and on real data,** at 9% and 6% fewer bytes
  a second than the fastest library. It is missed on bitsets, where we write
  21% fewer bytes a second than `memcpy` (and 15% fewer than CRoaring).
- **Run-heavy bitmaps are the gap left,** at 2.2× (2.2× on census-income_srt,
  1.8× on weather_sept_85_srt). CRoaring keeps its runs in memory as the
  format's bytes and copies them. Ours converts each pair, and walks the runs
  once more for the count that the header needs. This row is 12% slower than
  in task 06d (47.6 against 42.6 µs): task 06g's one-pass size and cookie,
  which sped up the array-heavy row by 1.4×, cost it that, as task 06g reported.
- **The output is the same:** every library writes the same number of bytes
  for every input, and task 06d found the bytes identical.

## 3. Building an index

From sorted, distinct IDs to portable bytes. Nanoseconds
per ID, allocations per bitmap, and output size relative to the smallest:

| Implementation | Input | sparse | dense | run-heavy | real data | allocations | bytes |
|---|---|---|---|---|---|---|---|
| roarproof `encode_sorted` | proved by the caller | **0.848** | **0.753** | **1.00** | 0.639 | n/a (by design: the plan's `Vec` and the output, reserved once) | smallest (proved) |
| roarproof `encode_sorted_checked` | checked | 1.10 | 1.01 | 1.48 | 0.910 | the same | smallest (proved) |
| roarproof `from_slice` + `run_optimize` + `serialize` | any order | 5.44 | 5.68 | 8.45 | 7.69 | n/a (by design: a `Vec` per container) | +0 synthetic, up to +9.3% real |
| our two-pass encoder in C | trusted | 0.888 | 0.847 | 1.06 | **0.601** | 1 | the same as `encode_sorted` |
| CRoaring `roaring_bitmap_of_ptr`, `run_optimize`, `portable_serialize` (AVX2 build / its x86-64-v3 build) | any order | 5.51 / 5.48 | 3.85 / 2.98 | 3.78 / 3.09 | 4.06 / 3.45 | 703,546 / 5,898 / 25,612 | +0 synthetic, up to +9.3% real |
| roaring-rs `from_sorted_iter`, `optimize`, `serialize_into` | checked | 5.43 | 3.07 | 3.17 | 3.63 | 457,203 / 3,336 / 19,103 | +0 synthetic, up to +9.3% real |
| Go `AddMany`, `RunOptimize`, `ToBytes` | any order | 5.93 | 3.25 | 3.30 | 3.73 | 522,804 / 4,131 / 19,496 | +0 synthetic, up to +9.3% real |

In this table:

- CRoaring's default build is within 7% of its AVX2 build, at each level.
  roaring-rs's and Go's x86-64-v3 builds are slower than their defaults, or
  within 1%.
- Allocations are per bitmap, for sparse / dense / run-heavy.
- Times are task 06h's, medians of 7 passes, the better of two runs.
- "+0" means no byte more than the smallest output. On the real data sets
  every library writes the same bytes as our `from_slice` path, and the
  encoder's files are smaller: by 7 bytes on weather_sept_85, up to 23,359
  bytes (8.7%) on dimension_003 and 9.3% on dimension_008.
- Go writes with `ToBytes`, as the protocol says.
- Peak memory, one process per input (sparse / dense / run-heavy, in MB,
  including the loaded input; task 06h measured it again and every figure is
  within 1 MB):

  | Implementation | sparse | dense | run-heavy |
  |---|---|---|---|
  | CRoaring | 90 | 40 | 142 |
  | roaring-rs | 97 | 68 | 265 |
  | Go | 184 | 69 | 267 |
  | roarproof | 113 | 82 | 263 |

Rattle's allocator has no counting hook, so roarproof's allocations are the
ones its code makes by design, and every implementation's peak memory is
reported beside them.

**Targets, set before measuring:**

- `encode_sorted` at least 1.5× faster than the fastest library on sparse and
  dense IDs, and at least 5× on run-heavy IDs, where a block without a gap
  costs two reads.
- `encode_sorted_checked` at least 1.2× faster than the fastest library.
- One allocation per bitmap.
- Output never larger than any library's. The encoder's `smallest` clause
  proves this one.

**What the C port tells us:** the gain is the design's, and the proofs cost
almost no speed. Over the 15 inputs the two are level (`encode_sorted` takes
1.04 times the C port's time, geometric mean). `encode_sorted` is 11% faster on
dense IDs, and takes twice as long on dimension_003 and dimension_008, sets of
many tiny bitmaps.

**What we found** (task 06h; tasks 06b and 06d wrote the encoder):

- **The encoder is the fastest on every input.** Against every build of every
  library, the x86-64-v3 ones included, `encode_sorted` is 3.1× (wikileaks-noquotes
  and run-heavy IDs) to 23× (dimension_008) faster: 4.0× on dense IDs, 6.4× on
  sparse, 3.1× on run-heavy and 5.4× on real data, and 6.0× over the 15 inputs
  (geometric mean). `encode_sorted_checked` is 2.1–4.9× faster on those four.
- **The targets:** met on sparse and dense IDs and for the checked version.
  Missed on run-heavy IDs (3.1× against 5×), and on allocations: the plan's
  `Vec` grows as pass 1 goes, beside the one output buffer. Never larger is
  proved by its `smallest` clause.
- **Our generic path** (`from_slice`, `run_optimize`, `serialize`) is level
  with the fastest library on sparse IDs and 1.9–2.7× slower on the rest.

## 4. Loading a file

The bytes that `serialize` wrote for each of workload 2's 15 inputs, in
memory, treated as untrusted. Microseconds to read every bitmap of the input.
**Load** checks the bytes and copies them into bitmaps that own their data
(CRoaring `portable_deserialize_safe` then `internal_validate`; roaring-rs
`deserialize_from`; Go `ReadFrom` then `Validate`; roarproof `deserialize`),
and frees each one before the next. **Open in place** checks them and copies no
container (CRoaring `portable_deserialize_size`, `portable_deserialize_frozen`
and `internal_validate`; Go `FromBuffer` then `Validate`; roarproof
`View::new`). roaring-rs has no such call.

| Input | roarproof load | fastest library load | ratio | roarproof open | fastest library open | ratio |
|---|---|---|---|---|---|---|
| sparse | **5,026** | 8,273 (Go) | 0.61 | **3,262** | 4,056 (CRoaring) | 0.80 |
| dense1 | 181 | **179** (roaring-rs) | 1.02 | 53.9 | **35.9** (CRoaring) | 1.50 |
| runs | **65.3** | 100 (roaring-rs) | 0.65 | **62.8** | 75.2 (CRoaring) | 0.83 |
| census-income | **224** | 241 (CRoaring) | 0.93 | 166 | **153** (CRoaring) | 1.09 |
| census-income_srt | **90.9** | 121 (CRoaring) | 0.75 | **78.0** | 86.3 (CRoaring) | 0.90 |
| census1881 | **351** | 455 (CRoaring) | 0.77 | **263** | 279 (CRoaring) | 0.94 |
| census1881_srt | **79.8** | 144 (CRoaring) | 0.55 | **39.8** | 50.2 (CRoaring) | 0.79 |
| dimension_003 | 1,078 | **1,058** (CRoaring) | 1.02 | **254** | 460 (CRoaring) | 0.55 |
| dimension_008 | **409** | 463 (CRoaring) | 0.88 | **90.5** | 184 (CRoaring) | 0.49 |
| dimension_033 | **63.9** | 96.1 (roaring-rs) | 0.66 | **23.0** | 34.6 (CRoaring) | 0.67 |
| uscensus2000 | **45.7** | 99.9 (roaring-rs) | 0.46 | **6.5** | 17.8 (CRoaring) | 0.37 |
| weather_sept_85 | **1,004** | 1,241 (CRoaring) | 0.81 | 733 | **724** (CRoaring) | 1.01 |
| weather_sept_85_srt | **172** | 261 (CRoaring) | 0.66 | **130** | 154 (CRoaring) | 0.84 |
| wikileaks-noquotes | **93.7** | 130 (roaring-rs) | 0.72 | **57.5** | 62.9 (CRoaring) | 0.91 |
| wikileaks-noquotes_srt | **55.1** | 68.3 (roaring-rs) | 0.81 | **17.0** | 27.8 (CRoaring) | 0.61 |

"Fastest library" is the fastest of every build. Medians of 7 passes, the
best of three runs for every implementation, since CRoaring's load moves by up
to 1.5× from one process to the next on this box. The minimum and maximum are
in [`docs/bench/results-06h/tables.md`](results-06h/tables.md).

**Open many, use one:** read every bitmap of a real set, then intersect the
middle two, as an index answering one query does. Microseconds:

| Set | roarproof, load / open | fastest library, load / open |
|---|---|---|
| census-income | 303 / 176 | 373 / **161** |
| census-income_srt | 91.8 / **78.1** | 170 / 91.4 |
| census1881 | 380 / **265** | 524 / 278 |
| census1881_srt | 80.3 / **40.3** | 159 / 55.6 |
| dimension_003 | 1,281 / **288** | 1,403 / 555 |
| dimension_008 | 450 / **105** | 564 / 199 |
| dimension_033 | 63.5 / **21.8** | 111 / 37.7 |
| uscensus2000 | 44.8 / **7.74** | 106 / 21.1 |
| weather_sept_85 | 1,242 / 745 | 1,519 / **737** |
| weather_sept_85_srt | 175 / **131** | 315 / 163 |
| wikileaks-noquotes | 93.0 / **56.8** | 146 / 64.4 |
| wikileaks-noquotes_srt | 55.4 / **19.0** | 99.6 / 29.1 |

Peak memory on weather_sept_85, one process per way (MB, including the 8.7 MB
of input): roarproof 29.3 loading, 18.1 opening; CRoaring 18.9 and 10.3; Go
21.5 and 12.0; roaring-rs 19.5 loading. Our harness holds the input twice
(the file it read, and a copy per bitmap), as roaring-rs's does, so
compare the drop from loading to opening: 11.2 MB for us, 8.6 for CRoaring,
9.5 for Go.

**What each check covers.** roarproof's `deserialize` and `View::new` are
proved to accept exactly the bytes that the spec's `decode` accepts
(`specs/Format.antt`). The damaged files confirm what that means in
practice: keys strictly ascending, array values strictly ascending, runs
ordered and apart, every count matching its container, the offset header
matching the containers, and no trailing bytes. The other
libraries' checked readers check bounds, the cookie, key order, array order,
runs, and bitset counts (recounted), but not the offset header (except
CRoaring's in-place open), not a run container's count (they recount it), and
not trailing bytes. [The damaged files](results-06h/damaged.md)
show the difference case by case.

**What we found** (task 06h; task 06g wrote the readers and `View`):

- **Loading:** `deserialize` is the fastest checked load on 13 of the 15
  inputs, and takes 0.74 times the fastest library build's time (geometric
  mean). It is level (1.02) on dense1 and dimension_003. It also checks more
  than any of them.
- **Opening in place:** `View::new` is the fastest on 12 of 15 (0.78 times the
  fastest library's time, geometric mean). It trails CRoaring's frozen open on
  the bitset-heavy inputs: dense1 (1.50×), census-income (1.09×) and
  weather_sept_85 (1.01×). Both check each bitset's count by counting its
  bits, and on dense1 CRoaring's default build opens in 36 µs against its AVX2
  build's 48: its AVX-512 count is what wins there. We are 1.11× behind its
  AVX2 build on dense1. We have not profiled `View::new`.
- **Open many, use one:** opening is the faster way for every library that
  has it, and ours is the fastest on 10 of the 12 sets: 1.7–2.7× faster than
  the fastest library on the sets of many small bitmaps (dimension_*,
  uscensus2000). It trails CRoaring on census-income (1.09×) and
  weather_sept_85 (1.01×).

## The overall number

The protocol's single figure: over every comparison, the geometric mean of
roarproof's median time divided by the fastest library build's, counting each
build of each library, x86-64-v3 builds included. Below 1 means faster.

| | 06a | 06b | 06c | 06d | 06e | 06f | 06g | **06h** |
|---|---|---|---|---|---|---|---|---|
| 100 comparisons (dense 10, successive 60, write 15, build 15) | 1.69 | 1.25 | 1.23 | 1.01 | 0.99 | 0.80 | 0.76 | **0.74** |
| comparisons we win | 30 | 44 | 45 | 46 | 46 | 55 | 59 | **61** |
| 115 comparisons (with loading) | | | | | | | | **0.74** (74 wins) |
| 100, the libraries' in-place calls allowed | | | | | | | | **0.86** (51 wins) |
| 115, the libraries' in-place calls allowed | | | | | | | | **0.84** (64 wins) |

Per workload, task 06h (÷ the fastest library build; then ÷ each library at its
fastest build):

| Workload | n | wins | ÷ fastest | ÷ CRoaring | ÷ roaring-rs | ÷ Go |
|---|---|---|---|---|---|---|
| dense, synthetic and in the cache | 10 | 5 | 1.09 | 1.09 | 0.58 | 0.49 |
| successive, real data | 60 | 37 | 0.89 | 0.82 | 0.59 | 0.37 |
| successive, in-place calls allowed | 60 | 27 | 1.13 | 1.04 | 0.71 | 0.47 |
| write | 15 | 4 | 1.22 | 1.19 | 0.78 | 0.30 |
| build (`encode_sorted`) | 15 | 15 | 0.17 | 0.16 | 0.16 | 0.15 |
| load | 15 | 13 | 0.74 | 0.67 | 0.63 | 0.33 |
| **all 100** | 100 | 61 | **0.74** | 0.70 | 0.51 | 0.32 |
| **all 115** | 115 | 74 | **0.74** | 0.70 | 0.52 | 0.32 |

The earlier figures come from each task's review, most of them pinned. Task
06h's roarproof runs are not pinned (`taskset` was refused to the agent), and
every implementation's figure is its better of two runs (three for loading). The
review repeated everything
[with roarproof pinned too](results-06h/review/overall.md): 0.75 over
the 100 (59 wins) and 0.74 over the 115 (72 wins). Each library runs on its
own default allocator: Rattle's for roarproof, glibc's for CRoaring and
roaring-rs, and Go's runtime. Tuning glibc's for this workload
[changes the result by less than 0.01](results-06h/review/overall-same-allocator.md).
All the rows are in [`docs/bench/results-06h/`](results-06h/), with the
commands in `make-tables.sh` there.

**What we found:**

- **Fastest overall holds on this machine:** 0.74 of the fastest library's
  time over the 100 comparisons and over 115, and 0.84–0.86 when the libraries
  may use their in-place calls. It is a geometric mean, not a clean sweep. We
  win 61 of the 100 comparisons, and lose 39. Our AVX-512 build, which only
  changes the count, gives 0.73 over the 100 (60 wins).
- **Where it holds with room to spare:** building an index (6.0× faster, all
  15 inputs), loading a checked file (13 of 15, 1.36× faster on average),
  opening files in place and using a few (10 of 12 sets), and real-data set
  operations on sets of many small bitmaps.
- **Where we trail:** counting an intersection in the cache (3.1× behind
  CRoaring's AVX-512 kernel), set operations on census-income and
  weather_sept_85 (1.4–3.0×), writing run-heavy bitmaps (2.2×), and any
  `andnot` against an in-place one (1.8×).
- **One machine.** All of this is one Intel CPU with AVX-512. We haven't
  measured an Intel CPU without it, or an AMD one.
