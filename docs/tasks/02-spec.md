# Task 02: the specification

Time box: 6 hours. Report: `docs/reports/02-spec.md`.

Start from `main` with task 01 merged: its Bazel module and `experiments/hello`
show how a crate builds here. Read `docs/reports/01-dialect-spike.md` first,
above all which Rust features to avoid and how long a proof run takes.

## Why

Milestones 3 to 5 prove code against this spec, and a later change to the spec
reopens every proof built on it. So the spec has to be small, obviously right
and easy to prove against. No implementation code in this task.

## What to write

Put the spec in `specs/`, as the layout in `README.md` says, as the `specs/` of
a `rattle_library` crate whose `src/lib.rt` is a stub, so that milestone 3 adds
code to the same crate. All definitions `abbrev pub`, as the `rattle` skill says.

### 1. The set model

- A model of a finite set of 32-bit integers. Use a sorted list of distinct
  `ℕ`, each below `2 ^ 32`, unless you find a reason not to: equality of sets
  is then equality of lists, cardinality is `length`, and iteration order is
  the list. Say in the report what you chose and why.
- The model operations: `contains`, `add`, `remove`, `and`, `or`, `andnot`,
  `xor`, `cardinality`, and the list that iteration yields.
- Prove that each operation keeps the model well formed, and that each one
  means what its name says: `contains (add x s) y ≡ true` iff `y ≡ x` or
  `contains s y ≡ true`, and the like for every operation. These lemmas are
  what milestones 3 and 4 will cite.

### 2. Containers

- The split of a value into a 16-bit key and a 16-bit low part, and back.
- The three containers, each with its invariant and an abstraction function to
  a set of 16-bit values in the model above:
  - array: sorted, distinct, at most 4,096 values
  - bitset: 1,024 64-bit words, holding more than 4,096 values
  - run: sorted, non-overlapping, non-adjacent runs, stored as in the format
    spec (start, length minus one)
- A bitmap: keys sorted and distinct, no empty container, and its abstraction
  to the 32-bit model.
- Prove that the abstraction of a well-formed bitmap is well formed, and that
  equal abstractions do not imply equal representations (a short
  counterexample with an array and a run container), so later tasks don't
  assume they do.

### 3. The portable format

- Read the format spec itself:
  `https://github.com/RoaringBitmap/RoaringFormatSpec` (curl its `README.md`).
  Follow it, not CRoaring or roaring-rs, and quote the section each definition
  follows in a comment.
- A predicate `valid : List ℕ → Type 0` on a byte buffer, and a decoder from a
  valid buffer to a bitmap. Cover both cookies, the run bitset, the offset
  header and its threshold, and all three container kinds. Little-endian.
- An encoder from a well-formed bitmap to bytes.
- State, but don't prove yet, the two theorems milestone 5 will prove: what
  the encoder writes is valid and decodes to the same set; and a valid buffer
  decodes to a well-formed bitmap. Write each as an `abbrev pub` of type
  `Type 0` (the statement, with no proof), not as a hole, so that
  `bazel build` can still exit 0.
- Check by `refl` that two small hand-made buffers, one per cookie, decode to
  the sets you expect. Write their bytes from the spec by hand and explain each
  byte in a comment.

## Rules for this task

- Don't prove the spec against itself in clever ways: if a definition needs a
  long proof to show it means what it says, simplify the definition.
- Prefer definitions that compute, so `refl` can check small examples.
- If something in the format spec is ambiguous, pick a reading, write it down
  in the report and in a comment, and move on.

## The report must also answer

- What model you chose and why; what you tried and dropped.
- Which lemmas are proven and which are open, with the exact `bazel` command.
- Anything in the format spec that was ambiguous, and how you read it.
- What milestone 3 should do first.
