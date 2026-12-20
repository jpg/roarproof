<!-- SPDX-License-Identifier: Apache-2.0 -->
# Array and run kernels, and block writes: design notes for task 06d

Tasks 06b and 06c take on two of the protocol's workloads: building from
sorted IDs, and bitset with bitset. These notes are about the rest, where the
gap is largest: the successive operations on real data, which mix arrays, runs
and bitsets, and writing an existing bitmap. They say where the time went at
the end of task 06a, what Rattle offers for faster code, which algorithms to
write, how to prove them, and in what order. Read them with
`docs/bench/PROTOCOL.md`.

## Where we stand

From task 06a's final runs (before its review, so check them against the 06a
report, and re-measure after 06b and 06c):

- **Successive operations:** 60 of the protocol's 100 comparisons. The
  geometric mean of our time divided by the fastest library's is 3.3. We
  already lead on some, such as uscensus2000 (about 0.5 for `or`, `xor` and
  `andnot`), and trail most on dimension_033 (`and`: 19) and census1881
  (count: 21).
- **Writing:** 15 comparisons, with a geometric mean of 3.6. The worst are the
  bitset-heavy and run-heavy sets (dense1: 13.6, census-income_srt: 11.1,
  census-income: 9.9), while dimension_003 and dimension_008 already lead.
- **A clue:** on census1881, our count costs nearly as much as our full `and`
  (51.5 µs against 57.8), but CRoaring's count is 4.5 times cheaper than its
  `and`. So there the time is in walking the keys or in the work per pair of
  containers, not in building results. Profile that before writing kernels.

What task 06a left, from `docs/reports/06a-part4-notes.md`:

- array with array: scalar two-pointer merges, straight from the two slices,
  with one allocation;
- run with run: no merge of runs: a large pair goes through two bitsets, and a
  small one through a merge of values;
- array with run, `and_len`: a search in the runs for each array value;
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
   - **Skewed sizes:** when one side is over 64 times smaller (CRoaring's
     threshold, and task 06a's for `and_len`), gallop: for each value of the
     small side, an exponential search and then a binary one in the large
     side, from where the last one ended. Scalar, with 06a's search lemmas
     (`proofs/Search.antt`).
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
   - **run with run,** all four operations: merge the runs as intervals,
     giving runs directly, then choose the result's kind as the code does
     today;
   - **array with run:** one forward pass over both, an array value against
     the current run, for `and`, `and_len` and `andnot`;
   - **run with bitset** is task 06a's (whole words filled or counted).
5. **Writing:** copy each container's body instead of pushing its bytes. A
   bitset is 1,024 words: in blocks of 8, `Simd<u64, 8>::to_le_bytes`, a store
   to a byte array, then `extend_from_bytes`. An array's values and a run's
   pairs go the same way, as `u16` lanes. The proof ties `to_le_bytes`'s
   per-lane contract to the spec's writers (`all_le_bytes`, `runs_bytes`), and
   `serialize`'s contract doesn't change. If the compiler makes poor code of
   that, a copying `asm fn` with the contract `out.new ≡ all_le_bytes …` is the
   fallback.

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
2. **Block writes.** The cheapest proof, for up to 15 comparisons.
3. **The scalar algorithms:** galloping, the array-with-run pass, merging
   runs, and the branch-free merges. Measure each.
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
