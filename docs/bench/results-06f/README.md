<!-- SPDX-License-Identifier: Apache-2.0 -->

# Task 06f results

Raw `RESULT` lines and the tables made from them by
`bazel-bin/experiments/bench/report`. See
`docs/reports/06f-run-and-mixed-kernels.md`.

- `baseline/`: this box, before any change (branch start, `82b96df`).
  `suite DIR successive 7` for every harness, run one at a time; roarproof
  twice (`roarproof.txt`, `roarproof-run2.txt`), unpinned, since `taskset` was
  refused in this session. The C, Rust and Go harnesses pin themselves to
  CPU 2. `roarproof-dense*.txt`: `suite DIR dense 7`, twice.
- `profile/`: part 1, the successive workload per pair of container kinds
  (`experiments/mixed`), ours and CRoaring default's, with `tables.md`; and
  the 06c loose end (`kernels-*.txt`, `experiments/kernels`).
- `stepN-*/`: one step each, `roarproof.txt` and `roarproof-run2.txt`, and
  `compare.md` / `compare-run2.md` against the step before (run 1 with run
  1, run 2 with run 2) and every library build in `baseline/`
  (`bazel-bin/experiments/mixed/compare_steps`). Steps 1–9 are kept, and
  directories with a letter are variants. 4a, 5a, 5b, 7a, 10a, 10b and 11
  were dropped; those with a `NOTE.md` say why.
- `bb-and-split.txt`: two bitsets' `and` taken apart (`profile_mixed bb`).
- `final/`: the profile per pair of container kinds at the end, and the
  baseline-to-final comparison.

`profile_mixed` is tagged `manual`: `bazel build //...` does not rebuild it,
so build `//experiments/mixed:profile_mixed` by name before profiling.
