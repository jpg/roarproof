<!-- SPDX-License-Identifier: Apache-2.0 -->
# CRoaring's time on census1881

**Finding.** In `or`, `xor` and `andnot` on `census1881`, about 40% of
CRoaring's published time is glibc's allocator handing memory back to the
system and getting it again. Nothing about roarproof changed, and nothing new is
proved.

## The cause

`bench_croaring_*` builds all the bitmaps, then for each pair makes a result and
frees it. On this set the results are at the end of the heap. Freeing one leaves
more than glibc's `trim_threshold` there, so glibc shrinks the heap, and the next
result has to fault its pages in again. Of the 12 real sets, this is the only one
with more than a few faults a pass.

A small program that repeats the harness's loop counted them (median of 7
processes, µs per pass):

| | `or` | `xor` | `andnot` | faults in `or` |
|---|---|---|---|---|
| built, glibc's defaults | 748 | 714 | 401 | 300 |
| built, no trimming | 398 | 375 | 207 | 0 |
| read from bytes, glibc's defaults | 397 | 330 | 191 | 1 |

Reading the bitmaps from bytes avoids the faults only because it leaves the heap
in another state.

## The harness itself

`croaring_harness.c` at `-O3` with CRoaring v5.7.1 (AVX2 build), 8 processes
each way in turn, median of their medians, µs per pass:

| | `or` | `xor` | `andnot` |
|---|---|---|---|
| glibc's defaults | 811 | 768 | 418 |
| no trimming | 456 | 427 | 267 |
| ratio | 0.56 | 0.56 | 0.64 |

```sh
export GLIBC_TUNABLES=glibc.malloc.trim_threshold=1073741824:glibc.malloc.mmap_threshold=33554432
bench_croaring_avx2 successive census1881.bin
```

The machine was a shared Intel Xeon at 2.10 GHz, not the `m7i.2xlarge` of the
published results, and the times without trimming ranged by up to 1.8× between
processes. The ratios are therefore rough.

## What it changes

The published times stand: each library runs on its own default allocator. With
these ratios, roarproof's lead over CRoaring's fastest build on the three rows
goes from 3.8, 3.5 and 2.9 times to about 2. Task 06h's review already ran every
comparison with glibc tuned, and the overall figure moved by less than 0.01
([the table](../bench/results-06h/review/overall-same-allocator.md)).

## The run

- **Proofs:** none run, because only documents changed. There are no open goals.
- **Time:** about half an hour.
- **Next:** if the benchmarks run again on the `m7i.2xlarge`, record a tuned row
  for each library that uses glibc, and keep its raw output.
