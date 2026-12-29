# Benchmarks and cross-reading tests

Task 06a's harnesses, which follow [the benchmark protocol](../../docs/bench/PROTOCOL.md).
The results and the decisions that the protocol leaves open are in
[the task's report](../../docs/reports/06a-benchmarks.md).

| Path | What |
|---|---|
| `c/croaring_harness.c` | CRoaring v5.8.3, built twice: `bench_croaring_default` (its defaults; AVX-512 is picked at run time on this CPU) and `bench_croaring_avx2` (`CROARING_COMPILER_SUPPORTS_AVX512=0`, its own switch) |
| `rust/` | roaring-rs 0.12.0 (`bench_roaring_rs`), through rules_rust and crate_universe, `-Copt-level=3`, default features |
| `goaring/` | [Goaring](https://github.com/jpg/goaring) v1.0.0 (`bench_goaring`), through rules_go, default build |
| `go/` | The legacy Go library, RoaringBitmap/roaring v2.37.0 (`bench_go`; its rows are named `go`), through rules_go, default build |
| `roarproof/` | roarproof (`bench_roarproof`), a `rattle_binary` with `o3 = True`, in the Rust dialect: only its own bookkeeping is unproved code; every call it times is roarproof's verified code |
| `c/encoder.c` | Task 06b's direct encoder ported to C (`bench_c_encoder`: workload 3 only, as `c-encoder`, plus `dump SET OUT`; `bench_c_encoder scalar suite DIR build` counts runs without AVX2, as `c-encoder-scalar`); `encoder_test` checks it against CRoaring's reader, and `encoder_test sizes DIR` compares its bytes with CRoaring's |
| `roarproof/src/sorted.rt` | Task 06b: the timed passes of `encode_sorted`, whose `requires` (strictly increasing IDs) is proved from one check of every set before timing (`roarproof/proofs/`). `bench_roarproof`'s build workload reports `from_slice+run_optimize+serialize`, `encode_sorted` and `encode_sorted_checked`; `bench_roarproof examples` and `bench_croaring_avx2 examples` print the bytes of the design notes' cases |
| `c/gen.c` | The seeded generator: the synthetic inputs and the cross-reading scripts |
| `tools/round.sh` | Times every build for the tables, in rounds (below) |
| `tools/results_tables.py` | Makes the tables of `docs/bench/RESULTS.md` from `round.sh`'s output |
| `tools/zip_to_set.py` | Turns each zip of `real-roaring-datasets` into a set file (run by a genrule) |
| `c/report.c` | Makes the tables from the harnesses' output; task 06h added `--best` (each row's lowest median over several runs), `--overall OURS`, `--rows OURS`, `--pair A B` and `--inplace-gain`; `--reuse-gain` came with Goaring |
| `c/damage.c` | Task 06h: `damage gen OUT.blobs` writes 28 hand-made portable files (3 valid, 25 damaged); `damage table NAME=FILE... < names` shows what each reader's `read` or `readopen` accepted |

Task 06h's modes: `suite DIR inplace R` (C, Rust and the Go
libraries: the successive operations through each library's in-place call),
`suite DIR reuse R` (Goaring only: the same operations, each written over the
result before), `load4 WHAT BLOBS...` (all five; workload 4: `load`, `open`, `load_use`, `open_use`, on the blobs that
`bench_roarproof dump DIR SET...` writes), `readopen IN OUT` (C, the Go
libraries, roarproof: `read` through the in-place open), and `bench_go xorcheck
SET...` (the legacy Go library's in-place `Xor` changed its argument in v2.34.0;
v2.37.0 doesn't). With `BENCH_GC=1` the Go harnesses leave the collector on. See
`docs/bench/results-06h/README.md`.

Third-party code and data are pinned by hash in `/MODULE.bazel` and fetched by
Bazel. Their targets are `manual`, so `bazel build //...` needs no network.

## Running

```sh
bazel build //experiments/bench:bench        # every harness, the inputs and the scripts
bazel run //experiments/bench:hash_inputs    # SHA-256 of every input

experiments/bench/tools/round.sh scratch/round     # every build, five rounds, about 20 minutes
bazel-bin/experiments/bench/report --best scratch/round/*.txt
python3 -I experiments/bench/tools/results_tables.py scratch/round scratch/round/extra
```

`suite DIR WHAT R` runs one untimed warm-up pass and `R` timed passes of
every workload (`WHAT` = `all`, `dense`, `successive`, `write` or `build`) on
every input. `dense A B`, `successive SET`, `write SET` and `build SET` run one
workload on one input, in its own process, so that its peak resident memory is
its own. The C, Rust and Go harnesses pin themselves to CPU 2 with
`sched_setaffinity`, as `taskset -c 2` would. Rattle's library has no
`sched_setaffinity`, so start `bench_roarproof` with `taskset -c 2`, as
`round.sh` does. Run them one at a time, with nothing else on the box.

Each timed result is one line:

```
RESULT impl workload input op per bytes allocs check rss_kb t1 .. tR
```

with each pass's time in nanoseconds. `report` divides by `per` (container
pairs × repeats for `dense`, 1,000 for `successive` to give µs, IDs for
`build`) or, for `write`, divides `bytes` by the time to give GB/s. `check` is
a cardinality or a sum of them for the operations, and `report` checks that
every implementation agrees.

## Cross-reading

```sh
S=bazel-bin/experiments/bench/data/scripts.bin
for each harness H with name W:   H run $S W.blobs
for each harness H with name R, and each W:   H read W.blobs W.by-R
sha256sum *.by-*      # all must be equal
```

`run` executes each script and writes every result as
`[u32 length][portable bytes]`. `read` deserializes each blob (with each
library's validating reader) and writes `[u32 count][values]`, or
`0xFFFFFFFF` if the library refuses it. `roundtrip IN OUT` reads one portable
bitmap and writes it back; with the two files in `experiments/format-testdata`,
the output must equal the input byte for byte.

## File formats

All words are little-endian `u32`.

- **Set file** (every input): `[bitmap count]`, then per bitmap `[n]` and `n`
  sorted, distinct IDs. A synthetic file holds one bitmap; a real-data file
  holds one per text file of its zip, in the order of the number in the file's
  name.
- **Script file:** `[script count]`, then per script `[op count]` and its ops,
  three words each: `[code | p << 8 | q << 16] [x] [y]`, over a pool of four
  bitmaps that start empty:

  | code | op |
  |---|---|
  | 1 | insert `x` into `p` |
  | 2 | remove `x` from `p` |
  | 3 | insert `x`, `x + 1`, …, `x + y - 1` into `p` |
  | 4, 5, 6, 7 | `p = q and x`, `or`, `xor`, `andnot` (`x` a pool index) |
  | 8 | remove the `x` smallest values of `p` (all of them, if fewer) |
  | 9 | run-optimize `p` |

  After its ops, each script's four bitmaps are its results.
