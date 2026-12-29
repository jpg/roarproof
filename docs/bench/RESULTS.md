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

- **Machine:** one core of an AWS `m7i.2xlarge` (Intel Xeon Platinum 8488C), Amazon
  Linux 2023, kernel 6.18. It has AVX-512, which Rattle doesn't target by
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
  | [RoaringBitmap/roaring](https://github.com/RoaringBitmap/roaring), default and `GOAMD64=v3` | v2.37.0 | its tests |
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

| Writer ↓ / reader → | roarproof | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring |
|---|---|---|---|---|---|
| roarproof | proved (milestone 5); 0 | 0 | 0 | 0 | 0 |
| CRoaring | 0 | — | 0 | 0 | 0 |
| roaring-rs | 0 | 0 | — | 0 | 0 |
| Goaring | 0 | 0 | 0 | — | 0 |
| RoaringBitmap/roaring | 0 | 0 | 0 | 0 | — |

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
Each of the readers of CRoaring, roaring-rs and RoaringBitmap/roaring accepts 7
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
| **roarproof** | **877** (**252**) | 546 (189) | **871** (251) | **869** (252) | **876** (252) |
| CRoaring, AVX2 build | 961 (374) | 524 (161) | 886 (313) | 883 (313) | 883 (312) |
| CRoaring, default build (AVX-512) | 2,731 (269) | **475** (**59.8**) | 2,665 (**235**) | 2,660 (**235**) | 2,660 (**235**) |
| CRoaring, default build, x86-64-v3 | 2,758 (268) | 479 (61.8) | 2,688 (241) | 2,700 (238) | 2,705 (238) |
| roaring-rs | 2,645 (773) | 687 (682) | 2,657 (771) | 2,641 (771) | 2,646 (770) |
| roaring-rs, x86-64-v3 | 2,267 (339) | 484 (216) | 2,265 (339) | 2,272 (339) | 2,272 (338) |
| Goaring | 995 (800) | 478 (65.4) | 996 (829) | 998 (838) | 989 (808) |
| RoaringBitmap/roaring | 1,535 (1,090) | 488 (65.1) | 1,318 (1,021) | 1,537 (1,069) | 1,575 (1,075) |

Each cell gives two figures:

- **Outside the parentheses:** 256 pairs from two synthetic sets of
  `[0, 2^24)` with p = 1/2, 2 MiB each. This workload is bound by memory.
- **In parentheses:** one pair, which stays in the cache, so it compares the
  kernels.

CRoaring's AVX2 build for x86-64-v3 is within 1% of the row shown, and the
`GOAMD64=v3` builds are within 5% of theirs. Every build, with its minimum and
maximum, is in [`tables.md`](results-goaring/tables.md). roarproof's separate
AVX-512 build and its scalar baseline weren't timed again: task 06h's figures for
them are in [its report](../reports/06h-final-measurement.md).

**Real data, successive operations** (`op(B[i], B[i+1])` over each of the 12
sets, all container kinds). Our time over the fastest library build's,
geometric mean over the 12 sets, and the sets where we are faster:

| Operation | ÷ fastest library | faster on | ÷ fastest, the libraries' in-place call allowed | faster on |
|---|---|---|---|---|
| `and` | 0.97 | 7 of 12 | 1.00 | 7 of 12 |
| `and` count | 1.26 | 4 of 12 | 1.26 | 4 of 12 |
| `or` | 1.16 | 5 of 12 | 1.21 | 5 of 12 |
| `xor` | 1.10 | 5 of 12 | 1.13 | 5 of 12 |
| `andnot` | 1.07 | 6 of 12 | 1.91 | 0 of 12 |
| all 60 | **1.11** | 27 of 60 | 1.27 | 21 of 60 |

The in-place calls are CRoaring's `*_inplace`, roaring-rs's `&=`, `|=`, `^=`
and `-=`, RoaringBitmap/roaring's `And`, `Or`, `Xor` and `AndNot` methods, and Goaring's
functions with the first operand as the destination, each on a copy
made outside the timed region. roarproof has no in-place calls, so its usual
time stands beside them. Every set and operation is in
[`rows.md`](results-goaring/rows.md).

The count column uses each library's count-only call; ours is `and_len`,
which counts without building the result.

Our time over each library's, at its fastest build and with its usual calls:

| Operation | ÷ CRoaring | ÷ roaring-rs | ÷ Goaring | ÷ RoaringBitmap/roaring |
|---|---|---|---|---|
| `and` | 0.81 | 0.69 | 0.92 | 0.51 |
| `and` count | 1.13 | 0.66 | 1.08 | 0.51 |
| `or` | 0.76 | 0.61 | 1.07 | 0.49 |
| `xor` | 0.74 | 0.46 | 1.05 | 0.22 |
| `andnot` | 0.71 | 0.58 | 0.99 | 0.34 |
| all 60 | 0.82 | 0.60 | 1.02 | 0.39 |

The same by set, over the five operations:

| Set | ÷ CRoaring | ÷ roaring-rs | ÷ Goaring | ÷ RoaringBitmap/roaring |
|---|---|---|---|---|
| census-income | 1.84 | 1.15 | 2.07 | 0.64 |
| census-income_srt | 1.25 | 0.40 | 1.34 | 0.59 |
| census1881 | 0.61 | 0.57 | 0.84 | 0.54 |
| census1881_srt | 0.58 | 0.47 | 0.80 | 0.29 |
| dimension_003 | 0.49 | 0.67 | 0.51 | 0.32 |
| dimension_008 | 0.53 | 0.69 | 0.53 | 0.21 |
| dimension_033 | 0.69 | 0.56 | 0.89 | 0.30 |
| uscensus2000 | 0.50 | 0.40 | 1.05 | 0.44 |
| weather_sept_85 | 1.96 | 1.31 | 2.65 | 0.61 |
| weather_sept_85_srt | 1.02 | 0.49 | 1.23 | 0.47 |
| wikileaks-noquotes | 0.90 | 0.58 | 1.06 | 0.36 |
| wikileaks-noquotes_srt | 0.66 | 0.42 | 0.77 | 0.26 |

**Targets, set before measuring** (in task 06a, for CRoaring):

- Within 10% of CRoaring's AVX2 build on every column, with every kernel
  proved against the same contract as the scalar loop.
- Within 10% of CRoaring's default (AVX-512) build on every column, with an
  AVX-512 kernel using `vpopcntq`. Rattle's x86 model has it, but the kernel's
  verdict holds only on processors that have it, so this is a separate build of
  roarproof. CRoaring instead picks its kernel at run time.

**What we found:**

- **Building a result in the cache** (`and`, `or`, `xor`, `andnot`): 19–33%
  faster than CRoaring's AVX2 build. Against its AVX-512 build we are 6%
  faster on `and` and 7% behind on the other three.
- **Counting in the cache** is where we trail most: 18% behind CRoaring's AVX2
  build, 3.2× behind its AVX-512 one (189 against 60 ns) and about 3× behind both
  Go libraries.
- **On 256 pairs** we lead every library build on the four operations that build
  a result, by 9% on `and` and 1–2% on the others. We are 15% behind on the
  count.
- **Goaring counts quickly and builds slowly** on these dense pairs. It counts one
  pair in 65 ns, but needs about 800 ns when it builds a result, against our 252.
  Each result goes into new memory, which is probably where most of that goes.
- **The AVX2 target** is met on every column but the count in the cache (18%
  behind). The AVX-512 target needs our AVX-512 build, which wasn't timed.
- **On real data, Goaring and roarproof are level.** We take 1.02 times as long
  over the 60 and each is faster on 30. Of all five implementations, we are the
  fastest on 27, Goaring on 26 and CRoaring on 7.
- **Each has its kind of data.** We lead on the sets of many small bitmaps
  (dimension_003 and dimension_008, twice as fast as Goaring) and on census1881.
  Goaring leads where the sets mix big arrays and bitsets: it is 2.1 times as fast
  as we are on census-income and 2.6 times on weather_sept_85.
- **Against the libraries' in-place calls** we are faster on no set for `andnot`
  (1.9× behind on average): taking values out of a copy you own is cheaper than
  building a new result. Goaring's in-place calls are slower than its usual ones
  here, by 1.2 to 1.5 times.
- **Goaring can also write over an earlier result,** and keep both operands. That
  takes 0.80 times its usual time for `and` and 0.63 times for `or`, `xor` and
  `andnot` ([the figures](results-goaring/reuse-gain.md)). No other library here
  has such a call, so it isn't counted anywhere on this page.
- **On census1881, half of CRoaring's time is the allocator's,** in `or`, `xor`
  and `andnot`. The harness makes a result and frees it, and the freed
  memory is at the end of the heap. glibc gives it back to the system, which has
  to supply it again, page by page, for the next result
  ([how we found it](../reports/census1881-allocator.md)). We timed that on this
  machine too, in one round with glibc told to keep its memory. The other two
  rows are each a middle round of the five:

  | census1881, µs per pass | `or` | `xor` | `andnot` |
  |---|---|---|---|
  | CRoaring | 724 | 678 | 366 |
  | CRoaring, glibc keeps its memory | 357 | 321 | 186 |
  | roarproof | 190 | 187 | 132 |

  So where our figures say that roarproof is 2.8–3.8× faster than CRoaring,
  1.4–1.9× is due to the libraries. The first table compares us with the fastest
  library, which is Goaring or roaring-rs on these three rows. Over all the
  comparisons, [the change is small](#memory-managers).

## 2. Writing an existing bitmap

To the portable format. Output gigabytes per second:

| Implementation | bitset-heavy | array-heavy | run-heavy | real data |
|---|---|---|---|---|
| roarproof | 14.2 | 8.61 | 6.27 | 7.28 |
| CRoaring (AVX2 build / default build) | 16.2 / 16.2 | 8.21 / 8.25 | 11.6 / 10.7 | 7.83 / 7.70 |
| CRoaring, x86-64-v3 (AVX2 build / default build) | **16.3** / 16.0 | 8.17 / 8.26 | **12.2** / 10.4 | **7.88** / 7.75 |
| roaring-rs (default / x86-64-v3) | 15.2 / 15.2 | 9.13 / 9.06 | 2.47 / 2.75 | 6.16 / 6.13 |
| Goaring (default / `GOAMD64=v3`) | 11.9 / 11.6 | **12.2** / 12.2 | 9.49 / 9.46 | 7.66 / 7.63 |
| RoaringBitmap/roaring (default / `GOAMD64=v3`) | 3.50 / 3.55 | 2.07 / 2.16 | 1.40 / 1.38 | 2.80 / 2.80 |
| `memcpy` of the same bytes | 17.4 | 16.6 | 51.4 | 14.6 |

**Target, set before measuring:** within 10% of `memcpy` on bitset-heavy bitmaps, and within 10% of
the fastest library on the others.

**What we found:**

- **Writing takes 1.29× the fastest library build's time** (geometric mean over
  the 15 inputs). We are faster on 3 of the 15: dimension_003 (0.98),
  dimension_008 (0.78) and dimension_033 (0.99), which hold many small bitmaps.
  CRoaring is the fastest on 10, and Goaring and roaring-rs on one each.
- **The target is met on real data,** at 8% fewer bytes a second than the fastest
  library. It is missed on bitsets, where we write 18% fewer bytes a second than
  `memcpy` (and 13% fewer than CRoaring), and on arrays, where Goaring writes 1.3
  times as fast as anyone else.
- **Run-heavy bitmaps are our largest gap,** at 1.9× (2.3× on census-income_srt,
  1.8× on weather_sept_85_srt). CRoaring keeps its runs in memory as the
  format's bytes and copies them. Ours converts each pair, and walks the runs
  once more for the count that the header needs.
- **Goaring is 1.1 times as fast as we are** over the 15, and is behind us on 5.
  It writes bitsets the slowest after RoaringBitmap/roaring, at 11.9 GB/s.
- **The output is the same:** every library writes the same number of bytes
  for every input, and task 06d found the bytes identical.

## 3. Building an index

From sorted, distinct IDs to portable bytes. Nanoseconds
per ID, allocations per bitmap, and output size relative to the smallest:

| Implementation | Input | sparse | dense | run-heavy | real data | allocations | bytes |
|---|---|---|---|---|---|---|---|
| roarproof `encode_sorted` | proved by the caller | 0.885 | **0.762** | 1.04 | 0.652 | n/a (by design: the plan's `Vec` and the output, reserved once) | smallest (proved) |
| roarproof `encode_sorted_checked` | checked | 1.14 | 1.02 | 1.50 | 0.910 | the same | smallest (proved) |
| roarproof `from_slice` + `run_optimize` + `serialize` | any order | 5.54 | 5.69 | 8.50 | 7.66 | n/a (by design: a `Vec` per container) | +0 synthetic, up to +9.3% real |
| our two-pass encoder in C | trusted | 0.931 | 0.845 | 1.05 | **0.607** | 1 | the same as `encode_sorted` |
| CRoaring `roaring_bitmap_of_ptr`, `run_optimize`, `portable_serialize` (AVX2 build / its x86-64-v3 build) | any order | 5.62 / 5.63 | 3.87 / 3.08 | 3.84 / 3.19 | 4.09 / 3.59 | 703,546 / 5,898 / 25,612 | +0 synthetic, up to +9.3% real |
| roaring-rs `from_sorted_iter`, `optimize`, `serialize_into` | checked | 5.63 | 3.16 | 3.20 | 3.67 | 457,203 / 3,336 / 19,103 | +0 synthetic, up to +9.3% real |
| Goaring `AppendSorted` | checked | **0.692** | 1.00 | **0.599** | 0.628 | 3 | +0 synthetic, up to +9.3% real |
| Goaring `FromSorted`, `MarshalBinary` (not counted) | checked | 1.27 | 1.07 | 0.459 | 0.656 | 6 | +0 synthetic, up to +9.3% real |
| RoaringBitmap/roaring `AddMany`, `RunOptimize`, `ToBytes` | any order | 6.15 | 3.32 | 3.32 | 3.72 | 522,804 / 4,131 / 19,496 | +0 synthetic, up to +9.3% real |

In this table:

- CRoaring's default build is within 2% of its AVX2 build, at each level.
  roaring-rs's x86-64-v3 build is slower than its default, and the Go libraries'
  are within 1%.
- Allocations are per bitmap, for sparse / dense / run-heavy.
- "+0" means no byte more than the smallest output. On the real data sets
  every library writes the same number of bytes as our `from_slice` path, and the
  encoder's files are smaller: by 7 bytes on weather_sept_85, up to 23,359
  bytes (8.7%) on dimension_003 and 9.3% on dimension_008.
- RoaringBitmap/roaring writes with `ToBytes`, as the protocol says.
- Goaring's second way is slower on sparse and faster on run-heavy IDs. Every
  library is counted by one way of building, so it's here only for the record.

Rattle's allocator has no counting hook, so roarproof's allocations are the
ones its code makes by design. Peak memory wasn't measured again: task 06h's
figures for the other libraries are in
[its raw results](results-06h/README.md).

**Targets, set before measuring** (before Goaring was among the libraries):

- `encode_sorted` at least 1.5× faster than the fastest library on sparse and
  dense IDs, and at least 5× on run-heavy IDs, where a block without a gap
  costs two reads.
- `encode_sorted_checked` at least 1.2× faster than the fastest library.
- One allocation per bitmap.
- Output never larger than any library's. The encoder's `smallest` clause
  proves this one.

**What the C port tells us:** the gain is the design's, and the proofs cost
almost no speed. Over the 15 inputs the two are level (`encode_sorted` takes
1.04 times the C port's time, geometric mean). `encode_sorted` is 10% faster on
dense IDs, and takes twice as long on dimension_003 and dimension_008, sets of
many tiny bitmaps.

**What we found:**

- **Two encoders are in a class of their own:** ours and Goaring's
  `AppendSorted`. Both write the file straight from the IDs, without a bitmap in
  between. `encode_sorted` is 3.0× (wikileaks-noquotes) to 24× (dimension_008)
  faster than the best of CRoaring, roaring-rs and RoaringBitmap/roaring, and 6.1× over the 15
  inputs (geometric mean). Goaring is 6.0× faster than the same three.
- **Between those two it's a draw.** We take 0.98 times Goaring's time, and are
  faster on 9 of the 15: on dense IDs (1.3×) and on most of the sets of small
  bitmaps. Goaring is faster on sparse IDs (1.3×), run-heavy IDs (1.7×) and
  dimension_033 (2.4×), among others.
- **Goaring checks its input and `encode_sorted` doesn't,** because its caller has
  proved that the IDs are in order. `encode_sorted_checked` does check, and takes
  1.38 times Goaring's time. It is faster on 4 of the 15, and still 4.3× faster
  than the best of the other three.
- **The targets, against the libraries that they were set for:** met on sparse and
  dense IDs and for the checked version. Missed on run-heavy IDs (3.1× against
  5×), and on allocations: the plan's `Vec` grows as pass 1 goes, beside the one
  output buffer. Never larger is proved by its `smallest` clause. With Goaring
  among the libraries, none of the targets for speed is met.
- **Our generic path** (`from_slice`, `run_optimize`, `serialize`) is level
  with the fastest of the other three on sparse IDs and up to 2.7× slower on the
  rest, except on uscensus2000, where it's faster.

## 4. Loading a file

The bytes that `serialize` wrote for each of workload 2's 15 inputs, in
memory, treated as untrusted. Microseconds to read every bitmap of the input,
with each library at its fastest build.

**Load** checks the bytes and copies them into bitmaps that own their data
(CRoaring `portable_deserialize_safe` then `internal_validate`; roaring-rs
`deserialize_from`; Goaring `UnmarshalBinary`; RoaringBitmap/roaring `ReadFrom` then
`Validate`; roarproof `deserialize`), and frees each one before the next:

| Input | roarproof | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring | roarproof ÷ the fastest |
|---|---|---|---|---|---|---|
| sparse | 5,110 | 7,095 | 10,266 | **3,601** | 7,877 | 1.42 |
| dense1 | 192 | 210 | **180** | 194 | 240 | 1.07 |
| runs | 65.0 | 126 | 101 | **35.4** | 375 | 1.84 |
| census-income | 223 | **155** | 413 | 199 | 465 | 1.44 |
| census-income_srt | 93.2 | 104 | 163 | **53.5** | 499 | 1.74 |
| census1881 | 355 | 239 | 784 | **179** | 524 | 1.99 |
| census1881_srt | 79.2 | 138 | 158 | **56.5** | 289 | 1.40 |
| dimension_003 | 1,077 | 1,062 | 1,073 | **961** | 2,685 | 1.12 |
| dimension_008 | 406 | 452 | 467 | **362** | 1,018 | 1.12 |
| dimension_033 | 62.8 | 109 | 101 | **51.1** | 213 | 1.23 |
| uscensus2000 | 44.7 | 106 | 100 | **43.1** | 117 | 1.04 |
| weather_sept_85 | 1,028 | 753 | 2,010 | **735** | 1,648 | 1.40 |
| weather_sept_85_srt | 175 | 243 | 300 | **103** | 902 | 1.70 |
| wikileaks-noquotes | 96.4 | 138 | 132 | **63.4** | 376 | 1.52 |
| wikileaks-noquotes_srt | 55.0 | 91.6 | 68.9 | **45.7** | 170 | 1.20 |

**Open in place** checks the bytes and copies no container (CRoaring
`portable_deserialize_size`, `portable_deserialize_frozen` and
`internal_validate`; Goaring `Open`; RoaringBitmap/roaring `FromBuffer` then `Validate`;
roarproof `View::new`). roaring-rs has no such call:

| Input | roarproof | CRoaring | Goaring | RoaringBitmap/roaring | roarproof ÷ the fastest |
|---|---|---|---|---|---|
| sparse | 3,266 | 1,915 | **1,409** | 4,960 | 2.32 |
| dense1 | 54.1 | **37.2** | 46.1 | 55.0 | 1.46 |
| runs | 63.3 | 75.1 | **25.2** | 304 | 2.51 |
| census-income | 160 | **70.5** | 76.4 | 256 | 2.26 |
| census-income_srt | 76.2 | 70.2 | **31.9** | 366 | 2.39 |
| census1881 | 263 | **78.3** | 86.0 | 317 | 3.35 |
| census1881_srt | **39.8** | 47.0 | 45.0 | 205 | 0.88 |
| dimension_003 | **251** | 469 | 648 | 1,543 | 0.54 |
| dimension_008 | **94.8** | 186 | 259 | 614 | 0.51 |
| dimension_033 | **22.0** | 35.1 | 40.7 | 141 | 0.63 |
| uscensus2000 | **6.49** | 18.0 | 35.4 | 64.0 | 0.36 |
| weather_sept_85 | 755 | 312 | **304** | 862 | 2.49 |
| weather_sept_85_srt | 128 | 136 | **66.2** | 674 | 1.94 |
| wikileaks-noquotes | **50.6** | 60.5 | 51.2 | 259 | 0.99 |
| wikileaks-noquotes_srt | **16.7** | 26.0 | 35.1 | 102 | 0.64 |

**Open many, use one:** read every bitmap of a real set, then intersect the
middle two, as an index answering one query does. Microseconds, loading / opening:

| Set | roarproof | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring |
|---|---|---|---|---|---|
| census-income | 306 / 176 | 285 / 86.8 | 500 / — | 201 / **78.6** | 475 / 266 |
| census-income_srt | 94.6 / 78.1 | 151 / 68.9 | 172 / — | 54.9 / **30.6** | 500 / 361 |
| census1881 | 380 / 263 | 322 / 81.6 | 846 / — | 177 / **80.8** | 523 / 319 |
| census1881_srt | 81.3 / **40.2** | 154 / 51.6 | 164 / — | 55.7 / 44.3 | 288 / 221 |
| dimension_003 | 1,295 / **296** | 1,411 / 557 | 1,604 / — | 958 / 648 | 2,681 / 1,539 |
| dimension_008 | 445 / **101** | 555 / 208 | 676 / — | 361 / 259 | 1,022 / 614 |
| dimension_033 | 62.4 / **21.8** | 163 / 38.1 | 110 / — | 47.5 / 38.2 | 215 / 135 |
| uscensus2000 | 43.0 / **7.54** | 128 / 21.8 | 108 / — | 39.7 / 34.1 | 117 / 65.2 |
| weather_sept_85 | 1,275 / 769 | 1,085 / 327 | 2,219 / — | 731 / **306** | 1,626 / 862 |
| weather_sept_85_srt | 182 / 130 | 348 / 146 | 314 / — | 102 / **66.9** | 896 / 695 |
| wikileaks-noquotes | 93.4 / 59.5 | 202 / 62.1 | 149 / — | 63.3 / **47.6** | 375 / 266 |
| wikileaks-noquotes_srt | 55.6 / **18.0** | 144 / 27.3 | 104 / — | 43.2 / 34.9 | 167 / 93.3 |

**What each check covers.** roarproof's `deserialize` and `View::new` are
proved to accept exactly the bytes that the spec's `decode` accepts
(`specs/Format.antt`). The damaged files confirm what that means in
practice: keys strictly ascending, array values strictly ascending, runs
ordered and apart, every count matching its container, the offset header
matching the containers, and no trailing bytes. Goaring checks all of that too,
without a proof. The other libraries' checked readers check bounds, the cookie,
key order, array order, runs, and bitset counts (recounted), but not the offset
header (except CRoaring's in-place open), not a run container's count (they
recount it), and not trailing bytes. [The damaged files](results-goaring/damaged.md)
show the difference case by case.

**What we found:**

- **Loading: Goaring is the fastest** on 13 of the 15 inputs, CRoaring and
  roaring-rs on one each. We are the fastest on none, and take 1.39 times the
  fastest library build's time (geometric mean). Against Goaring it's 1.36 times,
  against CRoaring 0.80 and against roaring-rs 0.63.
- **Opening in place:** `View::new` is the fastest on 7 of 15, mostly sets of small
  bitmaps, by up to 2.8 times. Goaring is the fastest on 5 and CRoaring on 3. Over
  the 15 we take 1.24 times the fastest library's time (geometric mean), 1.01
  times CRoaring's and 1.08 times Goaring's. The gap is widest on sets with large
  arrays, such as census1881 (3.4×).
- **Open many, use one:** opening is the faster way for every library that
  has it. Ours is the fastest on 6 of the 12 sets, by up to 2.9 times
  (uscensus2000), and Goaring's on the other 6.
- **CRoaring got faster since task 06h.** It opened census1881 in 279 µs with
  version 5.7.1, and does it in 78 with 5.8.3. That alone took our lead in opening
  sparse, census-income_srt and census1881, before Goaring.

## The overall number

The protocol's single figure: over every comparison, the geometric mean of
roarproof's median time divided by the fastest library build's, counting each
build of each library, x86-64-v3 builds included. Below 1 means faster.

Each implementation in the same way, against the best of the other four, over the
115 comparisons:

| | fastest on | ÷ the best of the others | its time ÷ roarproof's |
|---|---|---|---|
| Goaring | 46 | 1.12 | 0.98 |
| roarproof | 44 | 1.15 | 1 |
| CRoaring | 23 | 1.73 | 1.40 |
| roaring-rs | 2 | 2.42 | 1.91 |
| RoaringBitmap/roaring | 0 | 3.69 | 2.91 |

Per workload (our time ÷ the fastest library build's; then ÷ each library's at its
fastest build):

| Workload | n | wins | ÷ fastest | ÷ CRoaring | ÷ roaring-rs | ÷ Goaring | ÷ RoaringBitmap/roaring |
|---|---|---|---|---|---|---|---|
| dense, synthetic and in the cache | 10 | 5 | 1.14 | 1.14 | 0.61 | 0.67 | 0.52 |
| successive, real data | 60 | 27 | 1.11 | 0.82 | 0.60 | 1.02 | 0.39 |
| successive, in-place calls allowed | 60 | 21 | 1.27 | 1.03 | 0.72 | 1.02 | 0.47 |
| write | 15 | 3 | 1.29 | 1.21 | 0.79 | 1.10 | 0.32 |
| build (`encode_sorted`) | 15 | 9 | 0.98 | 0.16 | 0.16 | 0.98 | 0.15 |
| load | 15 | 0 | 1.39 | 0.80 | 0.63 | 1.36 | 0.37 |
| **all 100** (without loading) | 100 | 44 | **1.12** | 0.70 | 0.51 | 0.98 | 0.34 |
| **all 115** | 115 | 44 | **1.15** | 0.71 | 0.52 | 1.02 | 0.34 |

And over time, as the code and the libraries changed. The columns up to 06h are
against CRoaring, roaring-rs and RoaringBitmap/roaring at that time's releases. The last two
are this round, against those three and then with Goaring:

| | 06a | 06b | 06c | 06d | 06e | 06f | 06g | 06h | now, the same three | **now, with Goaring** |
|---|---|---|---|---|---|---|---|---|---|---|
| 100 comparisons (dense 10, successive 60, write 15, build 15) | 1.69 | 1.25 | 1.23 | 1.01 | 0.99 | 0.80 | 0.76 | 0.74 | 0.75 | **1.12** |
| comparisons we win | 30 | 44 | 45 | 46 | 46 | 55 | 59 | 61 | 58 | **44** |
| 115 comparisons (with loading) | | | | | | | | 0.74 (74 wins) | 0.76 (68 wins) | **1.15** (44 wins) |
| 100, the libraries' in-place calls allowed | | | | | | | | 0.86 (51 wins) | 0.86 (49 wins) | **1.21** (38 wins) |
| 115, the libraries' in-place calls allowed | | | | | | | | 0.84 (64 wins) | 0.86 (59 wins) | **1.23** (38 wins) |

All the rows are in [`docs/bench/results-goaring/`](results-goaring/), with the
commands in `make-tables.sh` there.

### Memory managers

Each library runs on its own default allocator: Rattle's for roarproof, glibc's
for CRoaring and roaring-rs, and Go's for the two Go libraries, with the garbage
collector off while we time and run between passes. We timed one more round of
the libraries with those settings changed. One round has no best of five, so this
table takes a middle round for everything else, and its first row differs a little
from the figures above:

| Our time over all 115 | ÷ fastest | ÷ CRoaring | ÷ roaring-rs | ÷ Goaring | ÷ RoaringBitmap/roaring |
|---|---|---|---|---|---|
| the usual settings | 1.15 | 0.72 | 0.53 | 1.02 | 0.35 |
| glibc keeps the memory it frees | 1.15 | 0.73 | 0.55 | 1.02 | 0.35 |
| Go's collector is on | 1.13 | 0.72 | 0.53 | 0.98 | 0.31 |

- **glibc's setting** saves CRoaring 1–4% and roaring-rs 1–3% over all, though
  half of CRoaring's time on three rows of census1881 (above).
- **Go's collector** costs Goaring 6–7% and RoaringBitmap/roaring 14%. Most Go programs run
  with it on, and then roarproof and Goaring change places, by 2% again. Writing
  over an earlier result, which we don't count, is Goaring's way to give the
  collector less to do.

**What we found:**

- **Goaring and roarproof are the two fastest, and too close to separate.**
  Goaring is ahead by 2% over the 115 comparisons, and by 2 to 4% in each of the
  five rounds. Without the loading, which it does 1.4 times as fast, we are ahead
  by 2%. With Go's collector on, we are ahead by 2% over all 115.
- **Both are well ahead of the rest.** We are 1.4 times as fast as CRoaring, 1.9
  times as fast as roaring-rs and 2.9 times as fast as RoaringBitmap/roaring. Goaring's
  figures are 1.4, 1.9 and 3.0.
- **"Fastest overall" no longer holds.** Until Goaring joined, we took 0.74 times
  the time of the fastest library on each comparison. Now it's 1.15 times, mostly
  because Goaring builds as fast as we do and loads faster. Against the other
  three at today's releases it's 0.76.
- **Where we lead:** results of dense operations (1.5× over Goaring on the ten),
  set operations and opening on sets of many small bitmaps, and the size of the
  files.
- **Where we trail:** counting an intersection in the cache (3.2× behind
  CRoaring's AVX-512 kernel), set operations on census-income and
  weather_sept_85 (1.8–3.0×), writing run-heavy bitmaps (1.9×), loading (1.4×),
  and any `andnot` against an in-place one (1.9×).
- **Where Goaring trails:** building the result of a dense operation (3.0 to 3.6
  times CRoaring's time in the cache), dimension_003 and dimension_008 (twice our
  time), and writing bitsets (27% fewer bytes a second than
  CRoaring).
- **One machine.** All of this is one Intel CPU with AVX-512. We haven't
  measured an Intel CPU without it, or an AMD one. Goaring's own race runs
  [on more processors, ARM among them](https://github.com/jpg/goaring/blob/main/BENCHMARKS.md).
