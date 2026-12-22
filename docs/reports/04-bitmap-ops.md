<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 04, the bitmap and its operations

**Status: done.** All six parts are in the build and proven, with no open goal:

1. `Container::to_vec` and `Container::from_sorted`;
2. the four two-pointer merges on ascending `&[u16]` (`src/merge.rt`);
3. `Container::and`, `andnot`, `or`, `xor`: a generic path for every pair of kinds, and both fast paths the task asks for;
4. `RoaringBitmap` (`src/bitmap.rt`) with `new`, `len`, `is_empty`, `contains`, `insert`, `remove`, `to_vec` and `from_slice`;
5. `RoaringBitmap::and`, `andnot`, `or`, `xor`;
6. `RoaringBitmap::run_optimize`.

No file is kept out of the build: `src/lib.rt` declares all of `array`, `bitmap`, `bitset`, `container`, `merge` and `run`. No file has `axioms`, `unproved` or `proved = False`; a `grep` over `src/`, `proofs/` and `specs/` finds none. I didn't change `specs/Model.antt`, `specs/Containers.antt`, `specs/Format.antt` or any lemma file from before this task. `git diff adad09a HEAD -- specs/` shows only new files under `specs/Lemmas/`, plus the new `pub mod` lines in the index `specs/Lemmas.antt`.

## How to check it

```
bazel build //...            # exits 0: the code, its proofs and specs/
bazel build //:roarproof     # the crate alone: exits 0
```

`infra/scripts/measure.sh cold //...` took 19.4 s (wall clock), with a peak RSS of 12 MB for the client, and exited 0. A warm `bazel build //...` takes 4 to 5 s.

To check that the build really checks the new code, I planted one bug at a time, saw `bazel build //...` refuse it, and then reverted it:

| Bug | What the build said |
|---|---|
| a false lemma in `specs/Lemmas/Merge.antt`, and another in `specs/Lemmas/Bitmap.antt` (before this session's summary) | refused: spec lemma files are checked |
| `RoaringBitmap::andnot` keeps an entry that is only on the right | refused at `andnot-loop-i-preserved` |
| `Container::from_bitset` makes an array of up to 4,097 values | `invariant_of-result-then-len-le4097` and `returns-then-len-le4097-clause-ok` (ContainerOk) |
| `BitsetStore::and` uses `\|` in place of `&` | refused: `bit_and` expected, `bit_or` found, in the loop invariant |
| `RoaringBitmap::and` keeps an empty container (`c.len() >= 0`) | refused at `and-loop-i-preserved` |

## What is proven

Every function below has its loop invariants in `proofs/Invariants.antt`. Answers that `default_tactic` doesn't find are in the files named.

### Values out and in (part 1; `src/array.rt`, `src/bitset.rt`, `src/container.rt`; answers in `proofs/Values.antt`)

- `ArrayStore::to_vec`, `ArrayStore::from_sorted` (`#[total]`), `BitsetStore::from_sorted` (inserts one value at a time).
- `Container::to_vec`: `result ≡ specs.values self.now`. An array copies its vector. A bitset or a run store uses a private `scan`, which tests each of the 65,536 values with `contains`.
- `Container::from_sorted(vals: Vec<u16>)`: requires `specs.Ascending vals`. It gives an array for at most 4,096 values, else a bitset, and ensures `specs.values result ≡ vals`, `ContainerOk` and `ContainerWriterForm`.
- `Container::copy`: `self.check()`, then `from_sorted(self.to_vec())`, with `values result ≡ values self`, `ContainerOk` and `ContainerWriterForm`. The bitmap operations use it for a key on one side only.

### Merges (part 2; `src/merge.rt`; answers in `proofs/Merge.antt`)

`merge::and`, `andnot`, `or`, `xor` take `(a: &[u16], b: &[u16])` and require `specs.Ascending a.now × specs.Ascending b.now`. They ensure `values { result ≡ specs.OP a.now b.now }` and `sorted { specs.Ascending result }`. Each is a main two-pointer loop plus tail loops (`'left`, and `'right` for `or` and `xor`). The invariant is `out ++ OP (drop i a) (drop j b) ≡ OP a b`.

### Container operations (part 3; `src/container.rt`, `src/bitset.rt`)

Each of `Container::and`, `andnot`, `or`, `xor` ensures `specs.values result ≡ specs.OP (specs.values self.now) (specs.values other.now)`, `ContainerOk` and `ContainerWriterForm`.

**The generic path, for every pair:** `to_vec` both sides, the merge from part 2, then `from_sorted`. I took this route over task 03's convert-to-bitsets route because its proofs are cheaper. The merge proofs reuse the `ext` and `contains_*` machinery, `from_sorted` needs only `Ascending`, and no word-level bit reasoning is needed for the general case. The bitset route would have put the word lemmas on the critical path of every pair.

**Fast paths (same contracts):**

| Pair | Operations | Path |
|---|---|---|
| bitset × bitset | `and`, `andnot`, `or`, `xor` | `BitsetStore::and/andnot/or/xor`: word by word over the 1,024 words (`a & b`, `a ^ (a & b)`, `a \| b`, `a ^ b`), counted with `count_ones`. Then `Container::from_bitset` makes an array (via `to_array`) if the count is at most 4,096. |
| array × bitset, array × run, bitset × array, run × array | `and` | `Container::keep_in`: keep the array's values that the other side `contains`. At most 4,096 values, so `from_sorted` gives an array. With the array on the right, `and_comm` turns the result around. |

**Every other pair uses the generic path (milestone 6):**

- `and`: array × array, bitset × run, run × bitset, run × run. Array × array is sent to the merge on purpose. `ArrayStore::contains` is a linear scan (task 03), so keeping one array's values in the other would cost O(n·m).
- `andnot`, `or`, `xor`: array × array, array × bitset, bitset × array, array × run, run × array, bitset × run, run × bitset, run × run.

Answers: `proofs/Words.antt` (bitset word operations), `proofs/FastPaths.antt` (`keep_in`, and the swapped `and`) and `proofs/Values.antt` (the merge `requires`). `from_bitset` and the bitset branches of the four operations are proved by `default_tactic` alone.

### The bitmap (parts 4 and 6; `src/bitmap.rt`; answers in `proofs/Bitmap.antt`)

`RoaringBitmap { entries: Vec<(u16, Container)> }` has the ghost invariants `ok: specs.BitmapOk entries` and `writer: specs.WriterForm entries`. Its model is `specs.Bitmap` (`λ entries. entries`), so contracts read through `specs.bitmap_values`.

- `new`, `check` (a no-op whose contract exports both invariants), a private `#[total] search` (a linear scan over the keys, with `found`/`missing`/`bound` clauses), `contains` (`#[total]`), `len -> u64` (`#[total]`; `result ≡ length (bitmap_values self.now)`), `is_empty`.
- `insert` and `remove`, with `values`, `fresh` and `present` clauses like the containers', now on 32-bit values. Keys and lows are `(x / 65536) as u16` and `(x % 65536) as u16`. `remove` drops a container that becomes empty.
- `to_vec(&self) -> Vec<u32>`: `result ≡ specs.bitmap_values self.now`, by two nested loops. It doesn't implement `Iterator`.
- `from_slice(values: &[u32])`: `specs.bitmap_values result ≡ specs.or values.now []`. **How "the sorted set" is stated:** `specs.or s []` is the model's own `or`, which adds each member of `s` to `[]` with `specs.add` (`or (x ∷ rest) t = add x (or rest t)`). So it is the sorted, duplicate-free set of the input, in any order and with any repeats. The loop invariant is `or (drop i values) (bitmap_values r) ≡ or values []`, and the step is the lemma `or_add_right`.
- `run_optimize(&mut self)`: `Container::optimize` on each container, in place (`core::mem::replace`), with `bitmap_values self.new ≡ bitmap_values self.old`, keeping `BitmapOk` and `WriterForm`. The step is `edit_replace_at`.

### Bitmap operations (part 5; `src/bitmap.rt`; answers in `proofs/BitmapOps.antt`)

`RoaringBitmap::and`, `andnot`, `or`, `xor` ensure `specs.bitmap_values result ≡ specs.OP (specs.bitmap_values self.now) (specs.bitmap_values other.now)`. The result is built as `RoaringBitmap { entries: out }`, so its `BitmapOk` and `WriterForm` are proof obligations too, and they are discharged.

Each is one two-pointer walk over both lists of entries:

- A key on one side only is copied (`Container::copy`) for `or` and `xor`, and for `andnot` on the left. It is skipped for `and`, and for `andnot` on the right.
- A key on both sides calls the container operation. An empty result is dropped (`if c.len() > 0`).
- `or` and `xor` have a `'left` and a `'right` tail loop, `andnot` a `'left` one, and `and` none.

The invariant is one generic predicate, `WalkAt F A B out i j` (`specs/Lemmas/BitmapOps.antt`). It says that `out` is `BitmapOk` and `WriterForm`, that its keys precede the keys left on both sides, and that `bitmap_values out ++ F (bitmap_values (drop i A)) (bitmap_values (drop j B)) ≡ F (bitmap_values A) (bitmap_values B)`. All four operations share its step lemmas.

## Spec lemmas added (all in new files)

- `specs/Lemmas/Merge.antt`:
  - `Precedes`;
  - `merge_block`: an operation whose members are `f` of its arguments' members, and which keeps lists ascending, splits where both fronts precede both backs;
  - the step lemmas `{and,andnot,or,xor}_{left,right,both}`;
  - `asc_*`, `and_nil`, `andnot_nil`, `ascending_drop`, `below_head`.
- `specs/Lemmas/MergeAt.antt`: the merge steps restated at positions `drop i a` and `drop j b`.
- `specs/Lemmas/Values.antt`: `filter_push`.
- `specs/Lemmas/Bitmap.antt`, the bitmap as a list of entries:
  - keys and values of `take`, `drop`, `++` and the entry at `i` (`keys_*`, `values_append`, `values_next`, `shift_next`);
  - `ContainersOk` and `WriterForm` of the parts (`ok_*`, `form_*`);
  - membership by container (`values_key`, `member_absent`, `member_at`, `key_before`, `key_after`, `around`);
  - replacing, inserting and dropping an entry (`ok_replace`, `ok_insert`, `ok_remove_at`, `values_replace`, `insert_existing`, `insert_new`, `remove_existing`, `remove_drop`);
  - cardinality (`card_*`) and `or_add_right`.
- `specs/Lemmas/BitmapEdit.antt`: the edits in the form the code leaves them (`set` at `i`), namely `edit_insert_at`, `edit_insert_new`, `edit_remove_at`, `edit_drop_at` and `edit_replace_at`.
- `specs/Lemmas/BitmapOps.antt`, the walk:
  - `Laws F f` (members, ascending, 16-bit), with instances for the four operations;
  - `or_nil`, `xor_nil`, `nil_xor`;
  - `shift_op`: an operation on two containers with one key is the shifted operation on their values;
  - `prec_shift`, `ok_suffix`;
  - `walk_push` and `walk_skip`;
  - the six steps `walk_{left,skip_left,right,skip_right,both,both_empty}`, each also at positions (`*_at`);
  - `below_at`, `below_end`, `walk_start`, `walk_end`, `walk_end_left`, `walk_end_right`.
- `specs/Lemmas/FastPaths.antt`: `filter_append`, `filter_keep`, `filter_skip`, `and_comm`.
- `specs/Lemmas/Words.antt`, for the bitset path:
  - `zip_words` (a definition), `zip_snoc`, `length_zip`, `get_zip`, `length_take_same`;
  - `words_snoc`;
  - `length_word`: `length (word_values base w n) ≡ specs.bits.count_ones n w`, via a lemma `peel` that counts the bottom bit first, using native `pow-suc` and `div-div-eq-div-mul`;
  - `word_short`, `words_short` (the count fits in `u32`);
  - `words_op`: if every bit of `g a b` is `f` of the bits of `a` and `b`, then `words_values 0 (zip_words g ws vs) ≡ F (words_values 0 ws) (words_values 0 vs)`.

**The hard parts:**

1. The merge invariants. The spec's `or` and `xor` are not merges, so every step needed `merge_block` and `ext`.
2. Stating the bitmap walk once for all four operations. `Laws F f` plus `merge_block` made the left, right and both steps generic. The cost moved to plumbing: the generated branch records (`way.if-kb-ka.branch`, `w2.out-is`, …) have to be chained by hand to name the next state, about 60 lines per operation.
3. The `count_ones` lemma. The library counts from the top bit down and `word_values` from the bottom up.

## Open goals and blockers

None. One refusal to record: a `bazel build //...` whose command line used `echo $?` was refused as unverifiable, so I ran the build and read the log with separate commands.

## Time and proof runs

- **Wall clock:** about 65 minutes, from 05:00:33 UTC to 06:05 UTC (by `date`), plus a final build before committing this report.
- **Proof runs:** about 62, counting `bazel run //:roarproof.dev` and `bazel build` together: about 30 before this session's context summary, and 32 after.
- **Typical run:** a `.dev` run with `--only` takes 3 to 10 s, and a warm `bazel build //...` 4 to 5 s.
- **Longest run:** the first full build of the session, 29.6 s. The cold build of the finished crate takes 19.4 s.

## What milestone 5 should do first

Write `RoaringBitmap::serialize` against `specs.encode`. The bitmap already carries `WriterForm` as an invariant, and task 02b proved that `normalize` is the identity on `WriterForm`. So the encoder can write `self.entries` as they stand, with no conversion, and its proof needs only the per-container writers. Then write `deserialize`, and state `EncodeIsValid` and `EncodeIsExact` of the bitmap's own `to_vec`. Every bitmap function here keeps `WriterForm`, and `run_optimize` gives the smallest form, so a round-trip test can start from `from_slice` followed by `run_optimize`.

## What milestone 6 should speed up first

1. **`Container::to_vec` for bitsets and runs.** It is a 65,536-step `contains` scan (`scan`), and it sits on every generic path and every `copy`. Words should be read bit by bit, and runs expanded directly.
2. **`Container::copy`.** It goes through `to_vec` and `from_sorted`, and it turns a run container into an array or a bitset. A real clone of the store would keep the kind and cost a `memcpy`.
3. **`BitsetStore::to_array`**, used by `from_bitset` after a small bitset result. It is another 65,536-step scan.
4. **Lookups.** `ArrayStore::contains` and `RoaringBitmap::search` are linear scans. Binary search would speed up `contains`, `insert`, `remove` and the `keep_in` fast path. With that, array × array `and` could use `keep_in` too.
5. **The generic pairs listed above,** especially run × run and array × array for `or`, `xor` and `andnot`. They allocate two vectors and a third for the merge.

Cheap now, for later tasks: `min` and `max` (the first or last entry and its container's first or last value), and `and_assign` and the other in-place operations, as `*self = self.and(other)` with the same contracts.
