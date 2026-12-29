<!-- SPDX-License-Identifier: Apache-2.0 -->
# Goaring joins the benchmark: report

29 December 2026. [Goaring](https://github.com/jpg/goaring) v1.0.0, the Go library
by roarproof's author, is now timed beside CRoaring, roaring-rs and RoaringBitmap/roaring
library. Every library was timed again at today's newest release. The figures are in
[the results](../bench/RESULTS.md), and the raw runs in
[`docs/bench/results-goaring/`](../bench/results-goaring/README.md).

## What is proven

Nothing new, and nothing proven changed: `git diff c983ab5 -- src specs proofs` is
empty. On the benchmark machine, at commit `37e634e`, both of these exited 0:

    bazel build //...
    bazel build //experiments/bench:bench

The first used the machine's usual setting, which reuses the recorded proofs of
Rattle's own libraries. It isn't the full `--define checked=off` check. The
commits since then change documents, `report.c`, `round.sh` and
`results_tables.py`, which no proof depends on.

## What we did

- **Goaring's harness** (`experiments/bench/goaring`): the same commands as the
  RoaringBitmap/roaring's, with `And`, `Or`, `Xor`, `AndNot`, `AndCount`,
  `MarshalBinary`, `AppendSorted`, `UnmarshalBinary` and `Open`.
- **Newer rivals:** CRoaring v5.7.1 to v5.8.3, RoaringBitmap/roaring v2.34.0 to v2.37.0, and
  Go 1.24.4 to 1.27.5. roaring-rs 0.12.0 is still the newest.
- **`tools/round.sh`** times all twelve builds in rounds that start with different
  builds, pinned to one core. The published figures are from five rounds.
- **Correctness first:** all five libraries read each other's 120,000 bitmaps for
  each pair with no mismatch, and Goaring refuses all 25 damaged files. `report`
  compared 21,109 pairs of results from the timed runs, with no mismatch.

## The answer

Over the 115 comparisons roarproof takes 1.02 times Goaring's time, 0.71 times
CRoaring's, 0.52 times roaring-rs's and 0.34 times RoaringBitmap/roaring's. "Fastest overall",
which task 06h found, no longer holds: against the best library on each comparison
we take 1.15 times as long, and win 44. Without Goaring it's 0.76 and 68 wins.

## Decisions

- **One way of building counts for each library.** `AppendSorted` is Goaring's.
  `FromSorted` and `MarshalBinary` have a row that doesn't count. `report.c` first
  counted both by mistake, which was found and fixed on practice runs, before the
  published round came back.
- **Writing over an earlier result isn't counted,** because only Goaring can do it
  and keep both operands.
- **Go's collector stays off in the timed passes,** as it was for
  RoaringBitmap/roaring. One more round has it on, and the results give both.
- **Peak memory and roarproof's AVX-512 build weren't measured again.** Task 06h's
  figures stand for the versions it used.

## Problems

- `round.sh` stopped without a message on three of its first four starts, before
  any timing. `ldd --version | head -1` fails when `head` closes the pipe early,
  and `pipefail` ends the script. It's fixed, and the timings aren't affected.
- Cross-reading ran out of memory in a small container when several readers ran at
  once. Run one at a time, they agree.

## The run

- **Time:** about an hour in all. The benchmark machine was on for 19 minutes, and
  the timing took 10 of them.
- **Proof runs:** two of `bazel build //...` on the benchmark machine. The first
  took 10 seconds after `//experiments/bench:bench`, which took three minutes and
  shares most of its work. The second changed nothing to prove.
- **Open goals:** none.
- **Next:** time a processor without AVX-512, or an AMD one, since every figure
  here is from one Intel CPU. In the code, loading is now the widest gap that
  covers a whole workload (1.4× behind Goaring on average), and large arrays in
  `View::new` are the place to start (3.4× behind CRoaring on census1881).
