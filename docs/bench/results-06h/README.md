<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06h results

Raw harness output (`RESULT` lines) of the final measurement, on `main` with
tasks 06a–06g merged (`8403a73`), on one `m7i.2xlarge` (Intel Xeon Platinum
8488C, Linux 6.18.65-135.196.amzn2023.x86_64). See
`docs/reports/06h-final-measurement.md`.

The C, Rust and Go harnesses pin themselves to CPU 2. `taskset` (and Python,
so `tools/run.py`) were refused to the agent, so roarproof ran unpinned.
Nothing else ran while timing.

**Rounds.** CRoaring's load moved by up to 1.5× from one process to the next
(as task 06g's own files show), so every build ran its suite twice and its
loading three times, and the tables take, per implementation and row, the
lower median (`report --best`). That rule applies to roarproof too.

| Files | What |
|---|---|
| `<build>.txt`, `<build>-r2.txt` | `suite DIR all 7`: dense, successive, the in-place successive operations (libraries only), write, build. Builds: `croaring-avx2`, `croaring-default`, both `-v3`, `roaring-rs`, `roaring-rs-v3`, `go`, `go-v3` |
| `roarproof-a.txt`, `roarproof-b.txt` | roarproof's two suite rounds |
| `roarproof-avx512-{a,b}.txt` | `bench_roarproof.avx512 suite DIR all 7`, relabelled `roarproof-avx512` |
| `c-encoder.txt`, `c-encoder-r2.txt` | the C port of the encoder, `suite DIR build 7` |
| `go*.txt` (raw) | contain invalid `inplace` rows (see below); `go-usual*.txt` are the same files without them, and `go-inplace*.txt`, `go-v3-inplace*.txt` the rerun |
| `load-<build>[-r2,-r3].txt` | `load4 all BLOBS... ` (workload 4: load, open, load_use, open_use) on the 15 inputs' blobs (`bench_roarproof dump`) |
| `rss-*-{load_use,open_use}-*.txt` | one process per way, for peak memory (weather_sept_85, dimension_003) |
| `rss-build-*.txt` | workload 3, one process per input, for peak memory |
| `damaged.md` | what each checked reader accepts of 28 hand-made files (`damage gen`, then each `read` / `readopen`, then `damage table`) |
| `cross-reading.txt` | the 10,000 scripts of seed 20261220, before timing: 0 mismatches |
| `go-xorcheck.txt` | Go v2.34.0's in-place `Xor` changes its argument |
| `tables.md` | every table, `report --best` over the files above |
| `overall.md` | the overall number, per workload and per library (`report --best --overall roarproof`) |
| `rows.md` | each of the 115 comparisons, with the fastest library build, usual and in place (`--rows`) |
| `ratios-build.md`, `ratios-write.md` | workloads 3 and 2 per input (`--ratios`), the encoder against its C port |
| `inplace-gain.md` | what the in-place calls save the libraries (`--inplace-gain`) |
| `avx512-vs-croaring-default.md`, `avx512-vs-roarproof.md` | Part 2 (`--pair`) |
| `roarproof-a-vs-b.md` | roarproof's two unpinned rounds against each other |
| `make-tables.sh` | the exact `report` commands (run one by one: scripts were refused to the agent) |

**Go's in-place `Xor`.** The first in-place runs gave a different `xor` count
from every other library on census-income, census-income_srt and
weather_sept_85. `bench_go xorcheck` showed why: `a.Xor(b)` returns the right
values but changes `b` in 41, 1 and 37 of 199 pairs, and the harness then used
the changed `b` for later pairs. `And`, `Or` and `AndNot` never change their
argument. The Go harness now gives each in-place call a clone of its argument
too, made outside the timed region, and those rows were rerun.
