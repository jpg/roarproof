<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06g results

Raw harness output (`RESULT` and `PROF` lines). `taskset` was refused to the
agent, so every roarproof file here was run unpinned, twice where it is
compared (`-a`, `-b`), on an otherwise idle box. The other libraries pin
themselves to CPU 2. See `docs/reports/06g-borrowed-ideas.md`.

- `before-roarproof-{a,b}.txt`, and one file per library build: the baseline
  on `main` at `c4e174c`, `suite DIR all 7`.
- `profile-*.txt`: `bench_roarproof profile-ops SET... 5` (task 06g's
  profile: whole op, key walk, copies by kind, pairs by kind, bitset decode,
  bitset allocation).
