# Task 04: the bitmap and its operations

Time box: 6 hours. Report: `docs/reports/04-bitmap-ops.md`.

Start from `main` with task 03 merged. This is milestone 4 in `README.md`: the
bitmap itself, and `and`, `or`, `andnot` and `xor` across every pair of
container kinds.

## Read first

1. The reading list in `CLAUDE.md`, and the `rattle` skill in full.
2. `docs/reports/03-containers.md`: what task 03 built and how. Task 03 built
   `ArrayStore`, `BitsetStore` and `RunStore`, the enum `Store` over them, and
   `Container` (a `Store` with the ghost invariants `ContainerOk` and
   `ContainerWriterForm`), all with the spec's `Container` as their model, and
   the six conversions. Read its "What milestone 4 should do first" and follow
   its patterns:
   - Build the bitmap on `Container`'s public API, and call `c.check()` after
     each change to an entry: its contract gives `ContainerOk` and
     `ContainerWriterForm` for the holder, which can't see the private
     invariant.
   - A method that reads no field of `self` doesn't get its invariant; task
     03 reads one with `let _ = self.field.len();`.
   - Loop invariants in `proofs/Invariants.antt`, and lemmas in
     `default_tactic`: with the right ones there, all of `Container` proved
     with no hand-written answer.
3. `specs/Model.antt`, `specs/Containers.antt`, the parts of `specs/Format.antt`
   that define `WriterForm`, and the lemma names in `specs/Lemmas/`. The meaning
   lemmas (`contains_and`, `and_iff`, `wf_and` and the rest), `ext`,
   `bitmap_wf` and `bitmap_contains_values` are the ones this task leans on.

## Rules for this milestone

The rules of task 03 hold here too. In short:

- Plain Rattle, written from scratch in `//:roarproof`. roaring-rs is a
  reference for algorithms only.
- The spec is fixed: add definitions and lemmas in new files, change none.
- `bazel build //...` exits 0 at every commit. Unfinished parts stay in files
  that `src/lib.rt` doesn't declare. Never `unproved`, `proved = False` or
  `axioms`.
- `.dev` for code; `bazel build //:roarproof` for new spec lemmas.
- Simple code that is easy to prove; `#[total]` wherever allocation allows.

## The plan: one correct path first, then fast paths

There are 9 ordered pairs of container kinds and 4 operations. Don't write 36
proofs. First give every pair one generic path that is simple to prove, then
add fast paths for the pairs that matter most, each with the same contract.

### 1. Values out and in

- `Container::to_vec(&self) -> Vec<u16>`, with
  `result ≡ specs.values self.now`, for each kind.
- `Container::from_sorted(values: Vec<u16>) -> Container`, requiring
  `specs.Ascending values`: an array if there are at most 4,096 values, else a
  bitset. It ensures `specs.values result ≡ values`, `specs.ContainerOk` and
  `specs.ContainerWriterForm`.

Task 03's conversions may already give most of this: reuse them.

### 2. Merges of sorted lists

On two strictly increasing `&[u16]`: `and`, `or`, `andnot` and `xor`, each
returning a `Vec<u16>` with `result ≡ specs.and a.now b.now` (and so on), and
the result strictly increasing. These are the classic two-pointer merge loops.
In task 01b, roaring-rs's scalar merges were proved *safe* by the default
tactic alone; proving them *correct* needs a loop invariant, which says what
the output so far is in terms of what is left of the two inputs. The spec's `or` and `xor`
are defined differently from a merge, so prove equality as lists with `ext`
and the `contains_*` lemmas: both sides are ascending and have the same
members.

### 3. Container operations

- `Container::and`, `or`, `andnot`, `xor` (`&self`, `&Container`) →
  `Container`, with `specs.values result ≡ specs.and (specs.values self.now)
  (specs.values other.now)` (and so on), `specs.ContainerOk` and
  `specs.ContainerWriterForm`.
- **The generic path, for every pair:** `to_vec` on both sides, the merge from
  part 2, then `from_sorted`. Task 03 suggested another route, which reuses its
  proven conversions: convert both sides to bitsets, combine them word by
  word, then convert to an array if the result holds at most 4,096 values.
  Either is fine: take the one whose proofs are cheaper, and say why. If you
  take task 03's route, part 2 can wait, and the bitset fast path below is the
  generic path itself.
- **Fast paths, with the same contracts:**
  1. bitset with bitset, all four operations: word by word over the 1,024
     words, then the count with `count_ones` (whose contract is
     `specs.bits.count_ones`), then an array if the result holds at most 4,096
     values. You need lemmas tying one word operation to `specs.words_values`,
     next to task 03's bit lemmas.
  2. `and` of an array with any container: keep the array's values that the
     other side contains. The result is an array.
- List every other pair as milestone 6 work in the report.

### 4. The bitmap

- `RoaringBitmap`: entries `(key: u16, Container)` in a `Vec`, with the
  invariants `specs.BitmapOk` (keys strictly increasing and 16-bit, no empty
  container) and `specs.WriterForm`. Its model is the spec's `Bitmap`, so
  contracts read through `specs.bitmap_values`.
- `new`, `len(&self) -> u64` (`result ≡ length (specs.bitmap_values
  self.now)`), `is_empty`, `contains(x: u32) -> bool`, `insert(x: u32) -> bool`
  and `remove(x: u32) -> bool`, with the same shape of contract as the
  containers, now on 32-bit values. `remove` drops a container that becomes
  empty.
- Split a value with `x / 65536` and `x % 65536` (as `u16`), so that the
  arithmetic is `specs.key_of` and `specs.low_of` directly.
- `to_vec(&self) -> Vec<u32>`, with `result ≡ specs.bitmap_values self.now`:
  this is iteration, in order. Don't implement `Iterator`: library iterators
  have no contracts for what they yield.
- `from_slice(values: &[u32]) -> RoaringBitmap`, in any order, by inserting
  each value, with `specs.bitmap_values result` equal to the sorted set of the
  input. Say how you state "the sorted set" (for example, adding each value to
  `[]` with `specs.add`).

### 5. Bitmap operations

- `and`, `or`, `andnot`, `xor` (`&self`, `&RoaringBitmap`) → `RoaringBitmap`,
  with `specs.bitmap_values result ≡ specs.and (specs.bitmap_values self.now)
  (specs.bitmap_values other.now)` (and so on), `BitmapOk` and `WriterForm`.
- One two-pointer walk over both lists of keys. A key on one side only is kept
  as it is (`or`, `xor`, and `andnot` for the left side) or skipped. A key on
  both sides calls the container operation, and an empty result is dropped.
- `bitmap_contains_values` turns membership in a bitmap into membership in one
  container, and `ext` turns equal membership into equal lists.

### 6. `run_optimize`

`run_optimize(&mut self)`: task 03's `Container::optimize` on every container,
keeping `bitmap_values`, `BitmapOk` and `WriterForm`.

## Not in this task

The portable format and its theorems are milestone 5, and speed is milestone
6. In-place operations (`and_assign` and so on), ranges, `min`, `max`, `rank`
and `select` can come later; note any that would be cheap now.

## The report must also answer

- What is proven, with the exact `bazel` command, and what is kept out of the
  build.
- Which pairs have fast paths, and which use the generic path.
- Which spec lemmas you added, and which proofs were the hard part.
- What the proofs cost: proof runs, a typical run's time, and the longest one.
- What milestone 5 should do first, and what milestone 6 should speed up first.
