<!-- SPDX-License-Identifier: Apache-2.0 -->
# Array and run kernels, and block writes: design notes for tasks 06d to 06f

Three tasks share these notes. They run at the same time on separate boxes,
and each brief says which files are its own:

- **06d, writing:** steps 5 and 6 of "The algorithms";
- **06e, arrays:** steps 1 to 3;
- **06f, runs and mixed pairs:** step 4.

"The order of work" below was written for one task; each brief gives its own
part of it. 06h then measures everything together.

Tasks 06b and 06c take on two of the protocol's workloads: building from
sorted IDs, and bitset with bitset. These notes are about the rest, where the
gap is largest: the successive operations on real data, which mix arrays, runs
and bitsets, and writing an existing bitmap. They say where the time went at
the end of task 06a, what Rattle offers for faster code, which algorithms to
write, how to prove them, and in what order. Read them with
`docs/bench/PROTOCOL.md`.

## Where we stand

From task 06a's final commit (`docs/bench/results-06a/end-roarproof.txt`
against the other libraries' `final-*.txt`; a pinned rerun from a fresh
clone in its review agreed within 2%). Re-measure after 06b and 06c:

- **Successive operations:** 60 of the protocol's 100 comparisons. The
  geometric mean of our time divided by the fastest library's is 1.48, and we
  are the fastest in 22. The worst are the sets that mix arrays and bitsets:
  census-income (`and` 6.2, `andnot` 6.0, count 4.1) and weather_sept_85
  (`andnot` 4.6, `and` 4.4), and the counts on array-only census1881 (4.9).
- **Writing:** 15 comparisons, with a geometric mean of 3.7. The worst are the
  bitset-heavy and run-heavy sets (dense1: 13.9, census-income_srt: 11.1,
  census-income: 10.4, weather_sept_85: 9.3, runs: 7.7), while dimension_003
  and dimension_008 already lead (0.9).
- **A clue:** on census1881 our `and` is 2.0 times the fastest library's time,
  but our count is 4.9 times, so the count gains little from not building a
  result. Its time is in the counting merge and the work per pair of
  containers. Profile that before writing kernels.

What task 06a left, from its report ("Where we are slower") and
`docs/reports/06a-part4-notes.md`:

- array with array: scalar two-pointer merges, straight from the two slices,
  with one allocation, and a binary search per value when one side is over 64
  times smaller;
- array with bitset, `or`, `xor` and `andnot`: the array becomes a temporary
  bitset first. Setting or flipping bits in a copy, value by value with
  `insert`, measured 3–16% slower, so it was taken back out (`or_into`,
  `clear_from` and `flip_into` are proved and unused);
- array with run: `and` keeps the array's values that the runs contain, with
  a search per value; `or`, `xor` and `andnot` go through two bitsets when a
  side holds over 2,048 values, and otherwise write the runs out as values and
  merge;
- run with run: `and`, `and_len` and `or` walk the runs once, but `andnot`
  builds the complement first and `xor` is `or` of two `andnot`s;
- `serialize`: still pushes byte by byte (`put_u64`).

**One correction to those notes:** they say nothing cheaper than pushes can be
proved for `serialize`. Rattle's own `Vec` has two bulk appends with plain
contracts, in `../rattle/rattle/library/alloc/src/vec/copying.rt`:

```rattle
impl Vec<u8> { pub fn extend_from_bytes(&mut self, bytes: &[u8])
    ensures { self.new ≡ self.old ++ bytes.now } }
impl<T: Copy> Vec<T> { pub fn extend_from_copies(&mut self, values: &[T])
    ensures { self.new ≡ self.old ++ values.now } }
```

Both copy in one block (`copy_in`), never calling `clone`. `Vec::zeroed(len)`
(`zeroed.rt`) gives zeros in one call, and `Simd::to_le_bytes`
(`library/core/src/simd/bytes.rt`) turns lanes into their little-endian
bytes.

## What Rattle offers

- **Portable `Simd<u16, N>`:** comparisons give a `Mask`, `Mask::to_bitmask`
  gives its lanes as bits, and `swizzle_dyn` and `swizzle_dyn_within` (which is
  `vpshufb`) shuffle by a vector of indices (`library/core/src/simd/`). As in
  task 06c, try this before writing assembly.
- **`asm fn` for `"x86-64-v3"` (AVX2):** the mnemonics in
  `../rattle/rattle/logic/assembly/src/Mnemonics/` include `vpcmpeqw`,
  `vpcmpgtw` (signed), `vpminuw`, `vpmaxuw`, `vpbroadcastw`, `vpshufb`,
  `vpalignr`, `vpunpcklwd`, `vpmovmskb` and `vmovdqu`, and on general
  registers `popcnt`, `tzcnt`, `blsr`, `pext` and `pdep`.
- **`asm fn` for `"x86-64-v4+vbmi2+vnni+vpopcntdq"` (AVX-512):** compares into
  `k` masks (`vpcmpeqw` there, `vpcmpltw`, `vpcmpneqw` and the rest),
  `vpcompressw` (which clears the leftover lanes, as `{z}` does), `vpermw`,
  `vpermt2w`, `kmovq` and `kortestq`. As in 06c, such code runs only in a
  separate build that names that processor.
- **Not there:** SSE4.2's `pcmpistrm`, on which CRoaring's `intersect_vector16`
  is built, and `vp2intersect` (which Sapphire Rapids lacks anyway).
- **Limits that shape the kernels** (`logic/assembly/README.md`, "Limits"):
  the code can't read past the end of a slice, call anything or allocate; an
  AVX-512 mask selects lanes of a register but not of memory; the contract has
  to fix every bit of a `&mut`; and the code computes only on its arguments, so
  a lookup table is passed in as a borrowed array.

## The algorithms

1. **Intersection of two arrays** (`and`, and the count for `and_len`).
   - **Skewed sizes:** task 06a searches the whole large side for each
     value of the small one, once the small side is over 64 times smaller
     (CRoaring's threshold). Gallop instead: an exponential search and then
     a binary one, from where the last one ended. Try it below 64 times too.
     Scalar, with 06a's search lemmas (`proofs/Search.antt`).
   - **Similar sizes, in blocks:** load 8 values from each side (16 bytes),
     compare each of A's with each of B's (broadcast each B value with
     `vpbroadcastw`, or compare with rotations of B's block), and OR the
     masks. The lanes of A's block that matched are the common values: emit
     them, then advance the block whose last value is smaller (both if they
     are equal). Each common value is found exactly once and in order, because
     the values are distinct: those found against B's block j are at most its
     last value, and those found later are larger. Values left over at the end
     of either array, fewer than a block, go through the scalar merge.
   - **Emitting the matches:** AVX2 has no compress. Use `vpmovmskb`, then
     `pext` with `0x5555` for one bit per lane, to index a 256-entry table of
     16-byte shuffles, then `vpshufb`, a 16-byte store, and an advance of
     `popcnt` lanes. Prove the table by its 256 cases (`refl`), as 06c does
     its nibble table. AVX-512's `vpcompressw` needs no table.
   - **For the count,** add `popcnt` of each mask and store nothing.
2. **Difference** (`andnot`): the same walk, but OR each block of A's matches
   over all the blocks of B that it meets, and emit its unmatched lanes when
   it is retired.
3. **Union and symmetric difference** (`or`, `xor`): their SIMD form needs a
   merge network (CRoaring's `union_vector16` uses `min`, `max` and shuffles),
   which is the hardest proof here. First write a branch-free scalar merge:
   compare, write the smaller, and advance each side by the comparison's
   result, which compiles to conditional moves rather than jumps. Leave the
   network for last.
4. **Runs:**
   - **run with run,** `andnot` and `xor`: one walk over both run lists,
     as task 06a's `and` and `or` already do, giving runs directly, then
     choose the result's kind as the code does today;
   - **array with run:** one forward pass over both, an array value against
     the current run, for `and`, `andnot`, `or` and `xor` (06a's `and_len`
     already works this way);
   - **run with bitset** is task 06a's (whole words filled or counted).
   - **array with bitset,** `or`, `xor` and `andnot`: copy the bitset's
     words once, then set, flip or clear the array's bits a word at a time,
     taking all the array's values in that word together, so each word is
     loaded and stored once. Task 06a's version called `insert` per value
     and was slower than building a temporary bitset.
5. **Writing:** copy each container's body instead of pushing its bytes. A
   bitset is 1,024 words: in blocks of 8, `Simd<u64, 8>::to_le_bytes`, a store
   to a byte array, then `extend_from_bytes`. An array's values and a run's
   pairs go the same way, as `u16` lanes. The proof ties `to_le_bytes`'s
   per-lane contract to the spec's writers (`all_le_bytes`, `runs_bytes`), and
   `serialize`'s contract doesn't change. If the compiler makes poor code of
   that, a copying `asm fn` with the contract `out.new ≡ all_le_bytes …` is the
   fallback.
6. **The encoder's bitsets** (`write_block` in `src/encoder.rt`). Today each
   ID goes through `BitsetStore::insert`, which loads its word, tests the bit,
   stores the word and adds to the count, though the block's IDs are distinct
   and its count is already known. Then `write_to` pushes the 1,024 words one
   at a time. Two ways to build the words, in a zeroed `[u64; 1024]`:
   - **per ID,** `words[low / 64] |= 1 << (low % 64)`, as the C port does by
     bytes. No test and no count, but IDs in the same word wait for each
     other's store;
   - **per word:** the IDs ascend, so gather a word's bits in a local while
     `low / 64` stays the same, and store it once when it changes. That
     removes the wait, but adds a branch per word.

   Which one wins depends on how many IDs fall in a word, so time both on
   dense1 and on the real sets, and keep one. Then write the words as step 5
   does.

   The proof: `write_block`'s contract asks for `container_bytes` of
   `plain_container`, which above 4,096 values is `bitset (to_bitset vs)`,
   with `vs` the block's low parts. `EncoderRuns.bitset_words` gets there from
   a `BitsetStore`; without one, use what it is made of: `words_unique` says
   that 1,024 words below 2^64 with `words_values 0 ws ≡ vs` are
   `to_bitset vs`, given `to_bitset_values`, `pack_words_length` and
   `pack_words_all` (`specs/Lemmas/Normalize.antt`). The loop's invariant is
   then that the words so far hold the IDs so far, which `set_bit_values`
   (`specs/Lemmas/Bits.antt`) steps for the per-ID form. The per-word form
   also has to say what the unfinished word holds.

## Getting a kernel's output into a store

A kernel can't grow a `Vec`, so give it a slice:

- `Vec::zeroed(n + slack)`, the kernel writes into `&mut v[..]` and returns the
  count `k`, then `truncate(k)`; or
- a scratch `[u16; 4096 + 32]`, then `extend_from_copies(&scratch[..k])`.

Stores of whole blocks write past the last match, so leave slack of one block
(8 lanes for AVX2, 32 for AVX-512). Because the buffer starts as zeros and
AVX-512's `vpcompressw` clears its leftover lanes, everything after the result
is still zero, so the contract can fix every bit: `out.new ≡ result ++ zeros`.
The AVX2 store writes shuffled lanes instead, so either clear the leftover
lanes in the table's shuffles (index `0x80`) or state what they hold.

## The contracts

The kernels meet the contracts of the code that they replace: task 04's
merges (ascending inputs, `specs.and`, `specs.andnot`, `specs.or` or
`specs.xor` of them, and an ascending result), and task 06a's `and_len`. No
spec definition changes; new lemmas go in new files.

## The order of work

1. **Profile** the successive workload, per data set and per pair of
   container kinds: the walk over keys, the choice of kernel, the kernels, the
   allocations, and building the result. Profile writing per container kind.
   Name the three largest costs before changing anything.
2. **Block writes.** The cheapest proof, for up to 15 comparisons. Then the
   encoder's bitsets, which use them, for the build workload's dense and real
   inputs.
3. **The scalar algorithms:** array with bitset by words, galloping, the
   array-with-run pass, single-walk run `andnot` and `xor`, and the
   branch-free merges. Measure each.
4. **Intersection and difference in `Simd`,** with the count. Then an AVX2
   `asm fn` if more than 10% remains to CRoaring's AVX2 build.
5. **AVX-512 versions** in the separate build that task 06c describes, if
   there is time.
6. **The merge network** for `or` and `xor`, if there is still time.

For each step, give the time before and after on the protocol's workloads, and
the size of its proof. Drop a step whose proof would take the rest of the time
box, and say what it would need.

## Pitfalls

- **Reading past the end.** CRoaring's kernels may read a little past an
  array; an `asm fn` can't. Stop the blocks a whole block before the end, and
  finish with the scalar merge.
- **Unsigned comparisons.** AVX2's `vpcmpgtw` is signed. Compare for equality
  only, or flip the top bit of both sides first, or use `vpminuw` and
  `vpmaxuw`.
- **Distinctness** is what makes each match unique. The proof uses the arrays'
  strict ascent, which `ArrayStore`'s invariant gives.
- **Match CRoaring's build.** Compare the AVX2 kernels with CRoaring's AVX2
  build, and the AVX-512 build with its default one, as task 06c does.
