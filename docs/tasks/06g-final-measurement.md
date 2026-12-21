<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06g: the final measurement

Time box: 4 hours. Report: `docs/reports/06g-final-measurement.md`.

Start from `main` with tasks 06a to 06f merged. This task decides what we can
claim: it measures everything once, on one box, by `docs/bench/PROTOCOL.md`.
It changes no code in `src/`, unless a merge left something slower than its
own task reported: then find out why first.

## Rules

As in task 06a. **Nothing else runs while you time:** no proof run, build or
helper agent.

## Part 1: the full suite

- All three workloads, against every build of every library: the usual ones
  and the `_v3` ones.
- The other libraries' in-place operations, as the protocol describes, beside
  their usual ones.
- The overall number the protocol defines, over every comparison and per
  workload: our time divided by the fastest library's, and by each library's.
  Give task 06a's, 06b's and 06c's beside it.
- Check each task's own claims (06c to 06f) against the merged code.

## Part 2: AVX-512

If task 06c left an AVX-512 build of roarproof, measure it against CRoaring's
default build, on every workload it affects.

## Part 3: the README

Fill in the tables and the "What we found" lines of `README.md`, "How we'll
compare them". Claim only what the tables show, and say where we trail.

## Not in this task

- **In-place or lazy operations for roarproof.** They would be new public
  functions. Say what the measurements suggest they would gain.
- **Other machines,** such as an AMD one and an Intel one without AVX-512.
  That is a separate run. Say which claims would need it.

## The report must also answer

- Whether "fastest overall" holds, against both the other libraries' usual
  operations and their in-place ones; and if not, what it would take.
- Which narrower claims hold with room to spare.
- What is proven, with the exact `bazel` command.
