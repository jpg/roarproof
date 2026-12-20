# Task 06b: encoding sorted IDs straight to portable bytes

Time box: 6 hours. Report: `docs/reports/06b-direct-encoder.md`.

Start from `main` with task 06a merged. `README.md`, "How fast could it be?",
calls this our best chance of beating CRoaring, roaring-rs and Roaring for Go:
an indexer that already has a term's IDs in increasing order writes the
portable bytes directly, without building a mutable bitmap first. Read that
section, the task 06a report, and **`docs/design/direct-encoder.md`** before
you start: it settles the size model, the plan (including the case where the
smallest file needs a run container that is larger than its array), the
algorithm, the proof plan and the test cases. Where this brief and the design
notes differ, the notes win.

## Rules

As in task 06a. This task adds new public functions, with full contracts; it
changes no existing contract.

## Part 1: the plan, in the spec

Before any code, write in a new spec file what the encoder computes, and prove
the facts that the code will cite.

- **A closed form for the size.** `length (specs.write bm)` as the header
  plus the sum of the container sizes, for each cookie: without runs,
  `8 + 8 × n`; with runs, `4 + (n + 7) / 8 + 4 × n`, plus `4 × n` more when
  `n ≥ 4`. Check both against the README's example below.
- **The choice for one block.** For a block of `c` values in `r` maximal runs,
  the container is the array (`2 × c` bytes) if `c ≤ 4096`, else the bitset
  (8,192), unless runs are used and `2 + 4 × r` is smaller. `ContainerOk`
  allows no other choice.
- **The choice for the whole bitmap.** Picking the smallest container for each
  block isn't enough. The first run container switches the cookie, which adds a
  flag bit for every block and changes the offset header. The README's
  example: 1,023 blocks of one ID each and one block of four consecutive IDs.
  Turning the four into a run saves 2 bytes, and the file grows by 122. It
  fails the other way too: a single ID makes an 18-byte file as an array and a
  15-byte one as a run container, because the run cookie's header is smaller.
  So compute the total twice, without runs, and with the best choice per block
  plus, if no block prefers runs, the cheapest block turned into one; keep the
  smaller. The design notes give the formulas. Prove that this is the smallest
  `encode` of any `BitmapOk` bitmap with these values.

## Part 2: the encoder

```rattle
pub fn encode_sorted(ids: &[u32]) -> Vec<u8>
    requires { specs.Ascending ids.now }
```

with two `ensures` clauses:

- **exact:** there is a `bm` with `BitmapOk bm`, `WriterForm bm`,
  `bitmap_values bm ≡ ids.now` and `result ≡ specs.encode bm`. Milestone 5's
  `EncodeIsExact` then says that `decode result ≡ Some bm`.
- **smallest:** for every `bm` with `BitmapOk bm` and `bitmap_values bm ≡
  ids.now`, `length result ≤ length (specs.encode bm)`. It says `encode`, not
  `write`: the design notes show a valid file outside `WriterForm` that beats
  every `WriterForm` one by 5 bytes, so against `write` the claim would be
  false.

Two passes:

1. **Plan.** Find each block's slice of `ids`, count its values and runs, and
   choose its container and the cookie, as in Part 1. Compute every offset and
   the total length.
2. **Write.** Allocate the total length once, then write the header and each
   container in order. Prove that every write fits, and that the bytes are
   `specs.encode bm` for the planned `bm`.

Also `encode_sorted_checked(ids: &[u32]) -> Option<Vec<u8>>` for untrusted
input: `None` exactly when `ids` isn't strictly increasing, and otherwise
`encode_sorted`'s result. The checked version reads the input once more; the
benchmark should show what that costs.

## Part 3: shortcuts

Each one is a proof obligation, and the README's point is that Rattle makes
the caller prove the precondition.

- **A block with no gap.** With strictly increasing IDs, a block's slice from
  `i` to `j` has no gap exactly when `ids[j - 1] - ids[i] ≡ j - 1 - i`. Then it
  is one run, found by reading two IDs. Prove it once as a lemma. The README's
  case: the 65,536 IDs 0 to 65,535 give a 15-byte bitmap (9 bytes of headers
  and one 6-byte run). Make that an example in the report.
- **Block boundaries by search.** The end of a block is the first ID at or
  above the next multiple of 65,536, which a binary search finds without
  reading the IDs between. With the first shortcut, a run of full blocks costs
  a few reads each.
- **Counting runs with AVX2, if the scan dominates.** Compare eight IDs with
  their predecessors plus one at a time (`Simd<u32, 8>`), and count the lanes
  that differ. Prove that the loop handles the last partial vector without
  reading past the end, and that a run stops at a block boundary even when the
  IDs go on consecutively (65,535 and 65,536).

## Part 4: measured fairly

Use task 06a's harness and its third workload (building an index).

- Compare `encode_sorted`, `encode_sorted_checked`, our `from_slice` then
  `serialize`, and each library's bulk builder and writer. Use sparse, dense
  and run-heavy sets, and the real data.
- Port the same two-pass algorithm to C and time it too, so that the benefit
  of the design is apart from the benefit of the language.
- Report time, allocations and output bytes. Where our files are smaller than
  a library's (for example, in the README's 122-byte case), give the exact
  sizes.

## The report must also answer

- What is proven, with the exact `bazel` command.
- The tables, and where we win, tie or lose, against each library and against
  the C port of our own algorithm.
- What the shortcuts gained, and what their proofs cost.
- Whether an `asm fn` for the run count would be worth it.
