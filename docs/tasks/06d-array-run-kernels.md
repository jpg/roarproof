<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06d: array and run kernels, and block writes

Time box: 6 hours. Report: `docs/reports/06d-array-run-kernels.md`.

Start from `main` with tasks 06a, 06b and 06c merged. After them, two of the
benchmark protocol's workloads still trail the other libraries: the
successive operations on real data, which mix arrays, runs and bitsets, and
writing an existing bitmap. Between them they make up 75 of its 100
comparisons, so they decide whether roarproof can be called the fastest
overall. Read the reports of tasks 06a (with
`docs/reports/06a-part4-notes.md`), 06b and 06c, and
**`docs/design/array-run-kernels.md`**: where the time goes, what Rattle's
`Simd` and `asm fn` offer for sorted `u16` arrays, the algorithms, how to emit
a kernel's output, and the order of work. Where this brief and the notes
differ, the notes win.

## Rules

As in task 06a: no contract on an existing public function or type changes,
so the proofs above a replaced body still hold; everything is proved;
`bazel build //...` exits 0 at every commit; never `unproved`,
`proved = False` or `axioms`; third-party code comes through Bazel, pinned by
hash. One more:

- **Nothing else runs while you time.** No proof run, build or helper agent
  may run during a timed pass. If you use helpers, stop them while you
  measure.

## Part 1: where the time goes

Profile the successive workload per data set and per pair of container kinds,
and writing per container kind, as the notes' first step says. Name the three
largest costs before changing anything. The baseline is task 06c's final
tables; measure it again if anything about the box has changed.

## Part 2: block writes

`serialize` copies each container's body in blocks instead of pushing its
bytes one at a time, with `Vec::extend_from_bytes` and `Simd::to_le_bytes`, as
the notes describe. Its contract doesn't change.

## Part 3: the scalar algorithms

What task 06a left, as its report lists it: array with bitset `or`, `xor`
and `andnot` without the temporary 8 KiB bitset, and faster than 06a's
copy-and-insert, which it measured and took back out; galloping for arrays of
moderately skewed sizes (06a searches only past 64 times); one pass for an
array with runs, for the operations that build a result; single-pass run with
run `andnot` and `xor`; and branch-free merges for `or`, `xor` and `andnot`.
Each one is proved, and measured on its own.

## Part 4: SIMD intersection and difference

Intersection, its count for `and_len`, and difference, with `Simd` first.
Then, if more than 10% remains to CRoaring's AVX2 build, the same kernels as
an AVX2 `asm fn`, proved against the same contracts. If there is time, the
AVX-512 versions, in the separate build that task 06c describes, compared with
CRoaring's default build.

## Part 5: the merge network, if there is time

SIMD `or` and `xor` through a merge network, as the notes' last step says.
Stop if its proof would take the rest of the time box, and say what it would
need.

## Part 6: measured for the claim

- The protocol's full suite, all three workloads, against the same builds of
  every library as task 06a, with the versions of each kernel (scalar, `Simd`,
  `asm fn`) side by side.
- Each library also built for the processor level that Rattle compiles ours
  for, x86-64-v3, as `docs/bench/PROTOCOL.md` describes. In 06a only ours was:
  Rattle emits BMI2 and AVX2 throughout, while CRoaring and roaring-rs
  compiled their general code for baseline x86-64 and chose only their SIMD
  kernels at run time.
- The other libraries' in-place operations, as `docs/bench/PROTOCOL.md`
  describes, beside their usual ones.
- The overall number the protocol defines, before and after this task: over
  every comparison, the geometric mean of our time divided by the fastest
  library's, and divided by each library's.

## Not in this task

- **In-place or lazy operations for roarproof.** They would be new public
  functions. Say what the measurements suggest they would gain.
- **Other machines,** such as an AMD one and an Intel one without AVX-512.
  Moving the box is the owner's decision, and a separate run.

## The report must also answer

- What is proven, with the exact `bazel` command.
- The tables and the overall number: where we lead, match or trail each
  library, and why.
- What each kernel's proof cost, and which were dropped and why.
- Whether "fastest overall" is now within reach, against both the other
  libraries' usual operations and their in-place ones, and what it would
  take.
