<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06e results

Raw harness output (`RESULT` lines) and the tables `report` makes from them.
`taskset` was refused to the agent, so every roarproof file here was run
unpinned, twice (`-a`, `-b`), on an otherwise idle box. The other libraries
pin themselves to CPU 2. See `docs/reports/06e-array-kernels.md`.
