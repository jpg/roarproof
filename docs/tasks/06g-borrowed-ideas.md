<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06g: what the other libraries do that we don't

Time box: 6 hours. Report: `docs/reports/06g-borrowed-ideas.md`.

Start from `main` with tasks 06a to 06d merged. Before the final measurement
(06h), take the known techniques that the other libraries use and roarproof
doesn't, and that no other task owns. A reading of their source beside ours
found the ones below. None is an experiment: each is standard in CRoaring,
roaring-rs or Roaring for Go. Read the reports of tasks 06a (with
`docs/reports/06a-part4-notes.md`), 06c and 06d, and
`docs/design/array-run-kernels.md`, "What Rattle offers" and "Pitfalls".

The sources, at the versions the benchmarks use, are in Bazel's external
repositories: CRoaring v5.7.1 (its amalgamation), roaring-rs 0.12.0 and
Roaring for Go v2.34.0. **Take the technique, not the text.** If you port a
table or a routine closely, say so in a comment, with its source and licence.

## Rules

As in task 06a: no contract on an existing public function or type changes;
everything is proved; `bazel build //...` exits 0 at every commit; never
`unproved`, `proved = False` or `axioms`. And:

- **Nothing else runs while you time.** No proof run, build or helper agent
  may run during a timed pass.
- **Measure your own baseline first,** on this box, and compare only with it.
  If `taskset` is refused, run each timing twice, unpinned, and report both.
- **Each idea is timed on its own,** and dropped if it doesn't help. Also time
  the 256 dense pairs and `encode_sorted`: task 06c slowed both down without
  meaning to.

## Other tasks run at the same time

Tasks 06e (two arrays) and 06f (runs, and mixed pairs) may still be running.

- **Yours to edit:** `src/bitmap.rt`, `src/bitset.rt`, `src/serial.rt`,
  `src/view.rt`, `src/inplace.rt`, and the plain copies: `to_vec` in `src/array.rt`, `copy` and
  `to_vec` in `src/run.rt`, and `copy` in `src/container.rt`.
- `src/container.rt` is otherwise 06f's, and `src/merge.rt` and
  `src/array_kernels.rt` are 06e's. If you need a change there, make the
  smallest one that works and name it in the report. If either task is merged
  by the time you start, its files are open to you.
- New proofs go in new files. In the lists that every task touches
  (`src/lib.rt`, `proofs/Lib.antt`, `proofs/Invariants.antt`, `specs/Lib.antt`,
  `specs/Lemmas.antt`), add your lines together in one block.
- Don't edit `README.md`, `docs/bench/PROTOCOL.md` or the design notes. Put the
  changes you would make in your report.
- Save results in `docs/bench/results-06g/`, and commit, after each step that
  you time: they are watched while you work.

## Part 1: where the time goes

Profile the successive workload over all twelve real sets, on `main` as you
find it: the walk over keys, the copies of unmatched containers, decoding a
bitset into an array, the kernels, and the allocations. Put the parts below in
order of what they cost, and take them in that order.

## Part 2: copies in blocks

`or`, `xor` and `andnot` copy every container whose key the other side lacks.
Ours push one value, pair or word at a time (`ArrayStore::to_vec`,
`RunStore::copy`, `BitsetStore::copy`), and the first two into a `Vec` that
starts empty and grows. The others allocate once and `memcpy`. In task
06f's profile (`docs/bench/results-06f/profile/`) ours take up to twice
CRoaring's time on census-income, but they are a small share of it, so this is
likely to gain less than Part 3. Use `Vec::extend_from_copies`, whose contract is
`self.new ≡ self.old ++ values.now`.

## Part 3: decoding a bitset

`BitsetStore::to_vec` tests a word's bits one at a time, up to 64 steps a word.
It runs whenever two bitsets, or a bitset and another kind, leave at most 4,096
values. Task 06f's profile (`docs/bench/results-06f/profile/`) shows what that
costs: on census-income, the 58 pairs of two bitsets take 1,174 µs for `and`
against CRoaring's 50, and 1,813 against 74 for `andnot`, but only 18 against
20 for `or`, which decodes nothing. That is a third of our whole `and`. If 06f
has already fixed it, take what is left.

- **By set bits:** `trailing_zeros`, then clear the lowest bit
  (`w & (w - 1)`), as all three libraries do. One step per value.
- **Count first.** For `and`, CRoaring counts before it allocates
  (`bitset_container_and_justcard`). If at most 4,096 values are left, it
  decodes straight from the two inputs' words into an array of exactly that
  size, and never builds the bitset. Do the same for `and`, `andnot` and `xor`,
  if it is faster than building and decoding.
- **By a table or `vpcompressb`:** CRoaring's AVX2 decoder uses a table of
  shuffles by byte, and its AVX-512 one compresses. Only if a profile still
  puts decoding on top.

`run_count` on a bitset also goes bit by bit. The others count the ends of
runs by word, `popcount(w & !(w << 1 | carry))`. It isn't in the race (only
`run_optimize` uses it), so it comes last.

## Part 4: the walk over keys

- **Skip ahead.** When one key is behind, the others jump to the next match by
  galloping (`ra_advance_until`, `advanceUntil`). Ours steps one key at a time.
  On uscensus2000, where few keys match, the walk is over half of `and`'s time.
- **Reserve.** Give the result's `Vec` its largest possible size up front
  (the smaller number of keys for `and`), instead of growing it.
- **`and_len` counts one whole bitmap before it starts** (`self.count()`),
  for the proof's sake. Task 06e may already have removed that. If not, get the
  bound some other way.

## Part 5: loading and saving, for callers too

Nobody will use a bitmap library without loading files, and our 100
comparisons don't include it. There is a caller already:
[indexproof](https://github.com/jpg/indexproof), a verified inverted index whose
file holds one portable bitmap per term. It opens a file with
`RoaringBitmap::deserialize` and `roarproof::serial`'s `read_u64s` and
`read_u32s`, and saves with `serialize`, `put_u32` and `put_u64`. So make these
fast here, under the contracts they have, and both libraries gain.

**A constraint for the whole task:** every `pub fn` in `src/serial.rt` stays, with
its contract. indexproof calls `read_u8`, `read_u8s`, `read_u16`, `read_u32`,
`read_u32s`, `read_u64`, `read_u64s`, `put_u16`, `put_u32` and `put_u64`.

1. **Read in blocks.** `read_u16s`, `read_u32s`, `read_u64s` and `read_pairs`
   read one number at a time into a `Vec` that grows. Check the length once,
   reserve, and load whole vectors. Then the checks: `is_ascending`,
   `runs_check` and `count_bits`, in blocks if the profile says so.
2. **Write lists in blocks:** `put_u32s` and `put_u64s`, beside task 06d's
   `u16` one, with `out.new ≡ out.old ++ all_le_bytes 4 vs` (or `8`).
3. **`serialize_into(&self, out: &mut Vec<u8>)`,** with
   `out.new ≡ out.old ++ specs.encode self.now`. `serialize` already works this
   way inside. A caller with its own buffer now pays for a second one and a
   copy.
4. **`max(&self) -> Option<u32>`,** from the last container. To check that a
   bitmap's IDs are below a bound, indexproof lists them all.
5. **`View`, for opening without decoding.** `View::new` checks a buffer in place,
   and its lifetime keeps the bytes unchanged. Give it what a caller needs to
   stop there:
   - `contains` by binary search over the keys, the values and the runs. Today
     it reads all of them, every time;
   - `len` and `max`, without decoding;
   - `to_bitmap(&self) -> RoaringBitmap`, equal to what `deserialize` gives on
     the same bytes, but with no checks and no `Option`: the view already
     carries the proof that the bytes are good. roaring-rs has an unchecked
     decoder too, but has to trust its caller (`deserialize_unchecked_from`).

Take them in this order, and stop where the time does. Items 2 to 5 are new
public functions, each with a full contract. They are the only ones this task
adds.

Then measure it, as a table of its own, **not** as part of the 100, on the bytes
that `serialize` wrote for the fifteen inputs of the writing workload:

- **Files we don't trust:** `deserialize`, and `View::new`, against each library's
  checked path: CRoaring's `roaring_bitmap_portable_deserialize_safe` with
  `roaring_bitmap_internal_validate`, roaring-rs's `deserialize_from`, and Go's
  `ReadFrom` with `Validate`. Say exactly what each of them checks, since they
  don't all check the same.
- **Many small bitmaps,** as in an index: the real sets have 173 to 15,482 each.
  Open all of them, then use one: decode everything first, or view everything
  and decode one.

## Part 6: what tasks 06d and 06e found, if there is time

- **Writing runs** still takes 1.9 times CRoaring's time on run-heavy bitmaps.
  CRoaring keeps its runs in memory as the format's bytes and copies them. Of
  our time, about a third is `RunStore::len`, which adds up the runs for the
  header, and the rest is converting the pairs. Two ways out: keep the
  cardinality in `RunStore` (its model must stay the same), or prove that a
  `&[(u16, u16)]` is its own little-endian bytes. `src/run.rt` is task 06f's
  while that runs, so take this last.
- **`array_kernels::and_len` tests a block's eight lanes one by one.** The mask
  has a bit per match, so `count_ones` gives the count. `and` can walk the
  mask's set bits as Part 3 does a word's.
- **`encode_sorted` takes twice the C port's time on dimension_003 and
  dimension_008,** sets of thousands of tiny bitmaps. It isn't the plan's
  allocation (06d tried). Profile the passes before changing anything.

## Not in this task

- **New set operations:** in-place, lazy or many-way ones, or operations on
  views. Say what indexproof's Boolean queries would gain from the last.
- **Changes to indexproof.** Say what it should change to use Part 5.
- **Anything no other library does.** Note the idea in the report instead.

## The report must also answer

- What is proven, with the exact `bazel` command.
- For each idea: which library it comes from, the time before and after on the
  protocol's workloads, the size of its proof, and whether it was kept.
- Which comparisons we still lose, by how much, and what the winner does
  differently there. This is the list to read before 06h.
- Which files outside your list you touched, and why.
