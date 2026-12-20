# Dense kernels: design notes for task 06c

The README's first workload: two bitset containers (1,024 words each) combined
with `and`, `or`, `xor` or `andnot`, and counted. Task 04 proved a word loop
for these, with `count_ones` per word. These notes say what Rattle offers for a
faster one, what to prove, and in what order. Read them with
`docs/bench/PROTOCOL.md`, whose first workload times this.

## The work per pair

Two inputs of 8 KiB and an output of 8 KiB: 24 KiB, which fits the 48 KiB L1
data cache of the box's CPU. So a fused loop that reads each input word once,
writes each output word once and counts as it goes should be limited by the
instructions, not by memory. CRoaring's AVX2 kernels count with a nibble
lookup (`vpshufb`) and a Harley-Seal adder tree; its AVX-512 ones use
`vpopcntq`.

## What Rattle offers

- **`Simd<u64, N>`:** `&`, `|`, `^`, loads (`from_slice`, `load_or`) and stores
  (`copy_to_slice`) with per-lane contracts, and no proof obligation for the
  operators (`GUIDE.md`, "SIMD"; `REFERENCE.md`, "Vectors"). There is **no
  per-lane `count_ones`**: a vector popcount has to be built from a nibble
  table on `u8` lanes (`swizzle_dyn_within::<16>`, which is `vpshufb`), then
  summed with widening casts. Whether the compiler turns that into good code
  is the first thing to measure.
- **`asm fn` for `"x86-64-v3"` (AVX2):** machine code proved against the same
  contract as a Rattle reference (`logic/assembly/README.md`). The x86 model
  has `vpand`, `vpor`, `vpxor`, `vpandn`, `vpshufb`, `vpsadbw` and `vpaddq`, so
  CRoaring's AVX2 method can be written and proved. The closest template is
  the zlib example's `hash_pass` kernel, whose proof is 115 lines
  (`examples/zlib/deflate/proofs/HashPass.antt`).
- **`asm fn` for `"x86-64-v4+vbmi2+vnni+vpopcntdq"` (AVX-512):** `zmm`
  registers and `vpopcntq` are in the model too (see
  `tests/programs/assembly/avx512*`). The catch is the verdict: the code runs,
  and the verdict covers it, only if both the crate and the program name that
  processor, and the verdict then holds only on processors that have those
  features. Elsewhere the program would die with `SIGILL`. So an AVX-512 kernel
  means a separate build of roarproof, not a choice made at run time as
  CRoaring makes it.

## The contracts

The kernels meet task 04's contracts, through its spec lemmas:

```rattle
fn and_words(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u32
    ensures words { out.new ≡ specs.zip_words bit_and a.now b.now }
    ensures count { result ≡ length (specs.words_values 0 out.new) }
```

and likewise for `or`, `xor` and `andnot` (`a ^ (a & b)`), and a count-only
`and_count(a, b) -> u32` for `and_len`. Task 04's `words_op` turns `words` into
the container contract, and its `length_word` ties `length (words_values …)`
to `specs.bits.count_ones`, which is what a popcount computes. The names here
are task 04's (`specs/Lemmas/Words.antt`): use them as they are.

## The order of work

1. **Profile the scalar loop** on the benchmark's dense input. Time the
   operation alone, the count alone, and the conversion of a small result to
   an array (task 03's `to_array` tries all 65,536 values, unless task 06a has
   replaced it). Check whether `count_ones` becomes `popcnt` in the `o3`
   build.
2. **`Simd` for the operation, `popcnt` for the count:** vector loads, the
   operation and a vector store, then the count from the stored words. This
   is the cheapest proof, and it may already be close.
3. **A vector count in `Simd`:** the nibble table, proved byte by byte (256
   cases, by `refl`), then the sums. Keep it only if it beats step 2.
4. **An AVX2 `asm fn`** if steps 2 and 3 leave more than 10% to CRoaring's
   AVX2 build: the fused loop of operation, `vpshufb` count and `vpsadbw`
   accumulation, proved against the reference loop.
5. **An AVX-512 `asm fn`, if there is time:** the same loop with `vpopcntq`,
   in a separate build. Compare it with CRoaring's default build, which uses
   AVX-512 on this CPU.

Each step: the time before and after, on the protocol's first workload, and
the size of its proof.

## Pitfalls

- **The last vector.** 1,024 words is a multiple of every vector width here,
  so there is no tail: state it in the `requires` (the array type), rather
  than prove a remainder loop.
- **The output's every bit:** an `asm fn` with a `&mut` must fix every bit of
  it in its contract. `out.new ≡ zip_words …` does.
- **Counting without storing:** for `and_len`, the count-only kernel must not
  write, so its contract has no `&mut`.
- **The comparison is per container pair.** A real bitmap's time also includes
  the walk over keys and the dropping of empty results: the protocol times
  both, and they shouldn't be mixed.
