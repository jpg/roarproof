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
