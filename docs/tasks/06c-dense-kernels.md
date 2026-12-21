# Task 06c: dense intersections, with SIMD and verified assembly

Time box: 6 hours. Report: `docs/reports/06c-dense-kernels.md`.

Start from `main` with task 06a merged (06b need not be). `README.md`, "How
fast could it be?", predicts that we can match CRoaring, roaring-rs and
Roaring for Go on dense intersections, and notes that loading the inputs,
counting the set bits and writing the result may cost more than the AND
itself. Read that section, the task 06a report, whose first workload is this
one, and **`docs/design/dense-kernels.md`**: what Rattle's `Simd` and `asm fn`
offer (no per-lane popcount in `Simd`; `vpshufb`, `vpsadbw` and AVX-512's
`vpopcntq` in the x86 model), the kernels' contracts in terms of task 04's
lemmas, and the order of work. Where this brief and the notes differ, the
notes win.

## Rules

As in task 06a: no contract changes, so a kernel must meet the contract of the
loop that it replaces, and the proofs above it don't change.

## Part 1: the scalar baseline

The bitset-with-bitset operations from task 04 (`and`, `or`, `xor`, `andnot`,
and the result's count): profile them on 06a's dense workload, and say where
the time goes (loads, the operation, `count_ones`, stores, the conversion of a
small result to an array).

## Part 2: `Simd`

Rewrite the word loops with Rattle's portable `Simd<u64, N>`: the operation
and the count in one pass, so that each word is read once. Read
`../rattle/rattle/docs/GUIDE.md`, "SIMD", and `REFERENCE.md`, "Vectors":
operators need no proofs, and each operation has a contract for one lane.
Prove the loop against the same contract as the scalar one, including its
last vector. Measure each operation.

## Part 3: `asm fn`, if `Simd` falls short

Rattle can prove handwritten assembly against a contract (see the zlib
example's "Inline assembly" in upstream's `rattle/examples/zlib/README.md`).
If Part 2 leaves a gap to CRoaring's AVX2 build, write the fused AND and count
as an `asm fn` with AVX2 (for example, a `vpshufb` popcount, or Harley-Seal),
proved against the same contract. Say what the proof took.

If there is time after that, the same loop for AVX-512 with `vpopcntq`
(`for "x86-64-v4+vbmi2+vnni+vpopcntdq"`). Rattle's model has it, but such a
kernel runs, and its verdict holds, only in a build whose crate and program
both name that processor, so it is a separate build of roarproof, measured
against CRoaring's default build.

## Part 4: measured fairly

06a's first workload, for all four operations and their counts, against
CRoaring built with AVX2 only and with its defaults (AVX-512), and against
roaring-rs and Go if 06a has them. Each library also built for x86-64-v3,
the level Rattle compiles ours for: the `_v3` targets that
`docs/bench/PROTOCOL.md` describes. Give the scalar, `Simd` and `asm fn`
versions side by side.

## The report must also answer

- What is proven, with the exact `bazel` command.
- The tables: where we match, beat or trail each library, and why.
- What each kernel's proof cost.
- Whether other loops (the array merges, the run conversions) would gain from
  the same treatment.
