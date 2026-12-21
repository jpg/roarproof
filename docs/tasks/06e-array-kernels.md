<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06e: array kernels

Time box: 6 hours. Report: `docs/reports/06e-array-kernels.md`.

Start from `main` with tasks 06a and 06b merged. The successive operations on
real data are 60 of the protocol's 100 comparisons, and roarproof takes 1.48
times the fastest library's time (geometric mean). This task takes on the
pairs of two arrays, where most of the values in the real sets are. Read the
report of task 06a, with `docs/reports/06a-part4-notes.md`, and
**`docs/design/array-run-kernels.md`**: where the time goes, what Rattle's
`Simd` and `asm fn` offer for sorted `u16` arrays, the algorithms (1 to 3 are
yours), and how to emit a kernel's output. Where this brief and the notes
differ, the notes win.

## Rules

As in task 06a: no contract on an existing public function or type changes,
so the proofs above a replaced body still hold; everything is proved;
`bazel build //...` exits 0 at every commit; never `unproved`,
`proved = False` or `axioms`; third-party code comes through Bazel, pinned by
hash. And:

- **Nothing else runs while you time.** No proof run, build or helper agent
  may run during a timed pass.
- **Measure your own baseline first,** on this box, before changing anything:
  the published tables come from another box of the same type. Compare your
  before and after only with each other. If `taskset` is refused, run each
  timing twice, unpinned, and report both; the review repeats them pinned.

## Other tasks run at the same time

Tasks 06d, 06e and 06f split one piece of work (`docs/design/array-run-kernels.md`)
and run on separate boxes, beside 06c. Each pushes its own branch and a person
merges them, so:

- **Yours to edit:** `src/merge.rt`, a new `src/array_kernels.rt`, and in
  `src/array.rt` the functions that take two arrays (`and_vec`, `andnot_vec`,
  `or_vec`, `xor_vec`, `and_len`, `and_search`), with their proofs. Array with
  bitset and array with run are task 06f's, and `write_to` is 06d's.
- **Leave the rest of `src/` alone.** If you need a change there, make the
  smallest one that works and name it in the report.
- **New proofs go in new files,** named after what they prove. The lists that
  every task touches (`src/lib.rt`, `proofs/Lib.antt`,
  `proofs/Invariants.antt`, `specs/Lib.antt`, `specs/Lemmas.antt`): add your
  lines together in one block, and don't reorder or reformat the others'.
- **Don't edit `README.md`, `docs/bench/PROTOCOL.md` or the design notes.**
  Put the changes you would make in your report.
- Your results go in `docs/bench/results-06e/`. Save them there, and commit,
  after each step that you time: they are watched while you work.

## Part 1: where the time goes

Profile the successive workload on the array-heavy sets (census1881,
wikileaks-noquotes, uscensus2000, dimension_033, and their `_srt` versions):
the walk over keys, the choice of kernel, the merge, the allocations, and
building the result. On census1881 our `and` takes 2.0 times the fastest
library's time but our count 4.9 times, so the count gains little from not
building a result: find out why first. Name the three largest costs before
changing anything.

## Part 2: the scalar algorithms

- Galloping for arrays of skewed sizes, from where the last search ended (06a
  searches the whole side, and only past 64 times smaller). Try it below 64
  times too.
- Branch-free merges for `or`, `xor` and `andnot`.

Each one is proved, and measured on its own.

## Part 3: SIMD intersection and difference

Intersection, its count for `and_len`, and difference, with `Simd` first.
Then, if more than 10% remains to CRoaring's AVX2 build, the same kernels as
an AVX2 `asm fn`, proved against the same contracts.

**Target:** within 10% of CRoaring's AVX2 build on `and`, the count and
`andnot`, on the array-heavy sets.

## Part 4: the merge network, if there is time

SIMD `or` and `xor` through a merge network, as the notes' last step says.
Stop if its proof would take the rest of the time box, and say what it would
need.

## Not in this task

AVX-512 kernels: they need the separate build that task 06c describes. Say
what you would expect them to gain.

## The report must also answer

- What is proven, with the exact `bazel` command.
- Before and after, per step, on the protocol's workloads, against every
  library build, with the size of each step's proof.
- What was dropped and why, and what it would need.
- Which files outside your list you touched, and why.
