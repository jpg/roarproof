<!-- SPDX-License-Identifier: Apache-2.0 -->
# Results with Goaring

The raw runs and the tables behind [the results](../RESULTS.md), from
29 December 2026: the first round with [Goaring](https://github.com/jpg/goaring),
and every other library timed again at that day's newest release. They ran on one
`m7i.2xlarge` (Intel Xeon Platinum 8488C, Linux 6.18.65), with nothing else
running, on commit `37e634e`. How it went is in
[the report](../../reports/goaring.md).

| Files | What |
|---|---|
| `raw/<build>-r<n>.txt` | Round `n` of five: `suite DIR all 7`, which is every workload but loading. `goaring` and `goaring-v3` are Goaring, and `go` and `go-v3` are RoaringBitmap/roaring |
| `raw/load-<build>-r<n>.txt` | The same rounds of loading: `load4 all BLOBS...` |
| `extra/keep-*.txt` | One round of the C and Rust libraries, with glibc told to keep the memory they free |
| `extra/gc-*.txt` | One round of the two Go libraries, with Go's collector on. Their rows end in `-gc` |
| `machine.txt`, `round.log` | The machine, the inputs' SHA-256 (the same as in task 06h), and when each build ran |
| `results-tables.md` | The tables of the results page (`experiments/bench/tools/results_tables.py`) |
| `tables.md` | Every table with its minimum and maximum (`report --best`) |
| `overall.md`, `rows.md` | The overall number, and each of the 115 comparisons (`--overall`, `--rows`) |
| `ratios-build.md`, `ratios-write.md` | Building and writing, by input (`--ratios`) |
| `inplace-gain.md`, `reuse-gain.md` | What the in-place calls save, and what writing over an earlier result saves Goaring (`--inplace-gain`, `--reuse-gain`) |
| `cross-reading.txt` | Every library reads what every other wrote: 0 mismatches |
| `damaged.md` | Which of 28 hand-made files each reader accepts |
| `make-tables.sh` | The commands that make all of these tables |

Each figure is the lowest of a build's five medians, for every implementation. A
build's middle round is 2 to 5% slower than its best, on average.
