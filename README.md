# roarproof

Formally verified Roaring bitmaps in [Rattle](https://github.com/anthropics/rattle).

> **Status:** early and private. We have machine-checked proofs for all three
> [containers][containers] and the conversions between them, for the
> [whole bitmap][bitmap]: `insert`, `remove`, `contains`, `len`, iteration, and
> `and`, `or`, `andnot` and `xor` across all nine pairings of container types,
> and for the [portable format][serial]. `serialize`, `deserialize` and
> `validate` do exactly what the [format's specification](specs/Format.antt)
> says, so what we write reads back as the same bitmap, and a validated buffer
> answers `contains` in place, without a copy. We read both of the format's
> official test files and write them back byte for byte. Rattle is an
> unmaintained research preview for x86-64 Linux. Do not use this library in
> production.

## What is a Roaring bitmap?

Imagine a job board where each listing has a number. To find open
[design jobs in Paris](https://ceruleanjobs.com/search/?department=creative-design&location=paris),
a search index can keep a set of listing IDs for each filter.

```text
design    { 7, 42, 65543 }
Paris     {12, 42, 65543 }
closed    {        65543 }
```

Listings 42 and 65543 appear in both `design` and `Paris`. That's the
*intersection*. Subtract `closed` and only 42 survives. The index can
answer the question without reading a single job description.

A **bitmap** gives each possible ID one bit. A 1 means the ID is in the set.
Intersection becomes a bitwise AND, which a CPU can do for many IDs at once.
The catch is space. Covering all possible 32-bit IDs takes 512 MiB per filter,
even if only three jobs match.

**Roaring** divides that space into blocks of 65,536 IDs and skips empty
blocks. The high 16 bits pick the block and the low 16 bits give the position
inside it. ID 7 is at position 7 in block 0. ID 65543 is at position 7 in
block 1. Each nonempty block gets its own choice of storage, called a
*container*.

| What's in the block | Container | [Portable size][format] excluding headers |
|---|---|---|
| A few scattered IDs | Array of sorted positions | 2 bytes per ID |
| Many scattered IDs | Bitset with one bit per position | 8,192 bytes |
| Stretches of consecutive IDs | Runs (start, length minus one) | 2 bytes plus 4 per run |

At 4,096 IDs the array and bitset tie. Add one more distinct ID and the
bitset is smaller. If all 65,536 IDs are present, a single run takes just
6 bytes. The same index can use all three representations for one filter.

![An array stores positions 7 and 42 in 4 bytes. For 32,768 IDs, a bitset of even positions takes 8,192 bytes, while a single consecutive run takes 6 bytes. Sizes exclude headers.](docs/images/roarproof-containers.svg)

## What is Rattle?

[Rattle](https://github.com/anthropics/rattle) is a Rust-like systems
programming language from Anthropic. You can give a function a *contract*
that says what its caller must establish (`requires`) and what the function
guarantees when it returns (`ensures`). You write those statements and their
proofs in [AnTT][antt], Rattle's proof assistant.

Here's the contract on [`Container::insert`](src/container.rt).

```rattle
pub fn insert(&mut self, x: u16) -> bool
    ensures values { specs.values self.new ≡ specs.add x (specs.values self.old) }
    ensures fresh { result ≡ not (specs.contains (specs.values self.old) x) }
```

The `values` clause says the new set is exactly the old set with `x` added.
The `fresh` clause says we return `true` exactly when `x` was missing. Both
must hold for every valid container, even when inserting `x` changes an
array into a bitset.

The container also promises to stay well formed. As a [test of the proof][test],
we changed `< 4096` to `<= 4096` in the array insertion code. That would let
an array grow to 4,097 entries. Rattle rejected the build.

Rattle checks proofs at build time. Even an expression like `ids[i]` in
plain Rattle requires [proof that the index is in bounds][bounds], so the
CPU can skip that check. Rattle's verified compiler backends can carry a
program's guarantees down to a model of x86-64 Linux. We still have to
[trust][trust] the compiler front end, the proof checker and the machine
model, and get the specification right.

## Why prove a bitmap library?

A search engine can be memory-safe and still show a closed job. One wrong
bit in the subtraction above would put listing 65543 back in the results.

With three container types on each side, intersection has nine possible
pairings. We have [proved][bitmap] that all nine return exactly the IDs in
both inputs, and the same for union, difference and symmetric difference.
For the job board, combining intersection and difference gives us this rule.

```text
id is in the result  ⇔  id is in design AND in Paris AND absent from closed
```

Where do those three sets come from? We're designing
[indexproof](https://github.com/jpg/indexproof), an immutable inverted index
in Rattle, to build a roarproof bitmap for each term in each field. Our goal
is to prove that searching the index after saving and reopening it returns
exactly the same IDs as a direct scan of the original terms.

The same [set model](specs/Model.antt) works for filtering rows in a
database or finding common neighbours in a graph. If an AI agent rewrites
the intersection loop in assembly, it has to prove that the new loop meets
the same contract. All three applications can keep their proofs.

That leaves an important question for reviewers. Does the contract cover
what the application needs? In our example, someone still has to establish
that the `closed` set is up to date.

## What we intend to prove

- **Set semantics.** Every operation (`add`, `remove`, `contains`, `and`, `or`,
  `andnot`, `xor`, cardinality, iteration) behaves exactly like the same
  operation on a mathematical set of 32-bit integers.
- **Container invariants.** Arrays stay sorted and hold at most 4,096 values.
  Bitsets hold more than 4,096. Runs are sorted, non-overlapping and
  non-adjacent. Conversions preserve the set.
- **The portable format.** Serialization follows the [Roaring format spec][format].
  Reading what we write gives back the same set. Validation rejects malformed
  input so readers can reuse the result while the bytes stay unchanged.

## How fast could it be?

We think we can match [CRoaring](https://github.com/RoaringBitmap/CRoaring)
(C), [roaring-rs](https://github.com/RoaringBitmap/roaring-rs#simd) (Rust)
and [Roaring for Go](https://github.com/RoaringBitmap/roaring) on dense
intersections. Our best chance of beating all three is **encoding sorted,
distinct IDs directly into portable bytes**. These are predictions. Some
[current conversions][containers] still try all 65,536 positions, and we
have no benchmark results yet.

**Dense intersections.** SIMD stands for *single instruction, multiple data*.
One AVX2 instruction can AND 256 membership bits at once. C and Rust offer
intrinsics for these instructions, and Go can use [assembly][go-asm]. Rattle
offers [SIMD vectors][simd] and lets us prove [handwritten assembly][asm]
against the same contract as the ordinary loop. All four can issue the same
instructions. Loading the inputs, counting the set bits and writing the
result may cost more than the AND itself.

**Writing an existing bitmap.** On x86-64, a bitset's words are already in
the byte order the format calls for. Writing one can be as simple as copying
8 KiB. Once memory bandwidth limits the copy, there's little room to win.

**Building an index.** An indexer often has the IDs for a term in increasing
order. A two-pass encoder could write them straight to their final
destination, skipping the cost of building and copying a mutable bitmap.

1. Count values and runs per block. Choose the layout and calculate the
   offsets for the [header](specs/Format.antt).
2. Write each container directly into its allotted space. Prove that every
   write fits and that decoding the bytes gives back exactly the input IDs.

There's a reason to plan the whole bitmap. Suppose 1,023 blocks hold one ID
each and one block holds four consecutive IDs. Turning those four into a run
saves 2 bytes. But the first run adds a flag bit for *every* block and
shortens the fixed header by 4 bytes. The file **grows by 122 bytes**
(`128 − 4 − 2`). Picking the smallest container every time can make a
larger file.

It can go the other way too. A bitmap of a single ID takes 18 bytes with an
array container: 8 for the cookie and the count, 4 for the descriptive header,
4 for the offset and 2 for the value. As a run container it takes **15**, even
though the run (6 bytes) is larger than the array (2). The run cookie carries
the count inside it and has no offset header below four containers, which
saves 7 bytes. A library that picks each container on its own, as CRoaring's
`run_optimize` does, writes the 18-byte file. The
[design notes](docs/design/direct-encoder.md) work through more cases.

AVX2 could spot gaps by comparing eight 32-bit IDs with their predecessors
at once. We'd have to prove the loop handles the last partial vector without
reading past the end, and splits runs at block boundaries even when the IDs
are consecutive, as 65,535 and 65,536 are.

Sometimes we could skip the scan entirely. Suppose the caller has proved
that 65,536 IDs are strictly increasing. If the first is 0 and the last is
65,535, there's no room for a gap. Reading just those two IDs is enough to
write a **15-byte bitmap** (9 bytes of headers and one 6-byte run). Any of
the four languages can take that shortcut. With a Rattle `requires` clause,
the build would reject a caller that couldn't prove the ordering. For
untrusted input we'd have to check the order first.

### How we'll compare them

The targets below are pencilled in before any measurement, and we'll report
them whether we hit them or not. Every blank (_tbd_) gets a measured value,
and every conclusion is written after the numbers are in.

**The setup**

- **Machine:** one core of an AWS `m7i.2xlarge` (Intel Xeon, _tbd_), Amazon
  Linux 2023. It has AVX-512, which Rattle doesn't target, so CRoaring is
  measured twice: built for AVX2 only, and with its defaults.
- **Implementations,** each pinned by version and hash:

  | Implementation | Version | Checked by |
  |---|---|---|
  | roarproof (Rattle, `o3`) | this repository, _tbd_ | machine-checked proofs |
  | [CRoaring](https://github.com/RoaringBitmap/CRoaring), AVX2 build and default build | v5.7.1 | its tests |
  | [roaring-rs](https://github.com/RoaringBitmap/roaring-rs) | 0.12.0 | its tests |
  | [Roaring for Go](https://github.com/RoaringBitmap/roaring) | v2.34.0 | its tests |
  | our two-pass encoder, ported to C | this repository | none: it isolates the design |

- **Data:** synthetic sparse, dense and run-heavy sets from a seeded
  generator, and the twelve standard [real-data sets](https://github.com/RoaringBitmap/real-roaring-datasets)
  of the Roaring papers and of CRoaring's own benchmark: `census-income`,
  `census1881`, `dimension_003`, `dimension_008`, `dimension_033`,
  `uscensus2000`, `weather_sept_85`, `wikileaks-noquotes`, and the sorted
  (`_srt`), run-heavy versions of four of them.
- **Method:** each workload timed on its own, single-threaded, the median of at
  least five runs. Input checks and compression settings are matched across
  libraries: the same `run_optimize` setting everywhere, and trusted input
  compared only with trusted input.
- **What we report:** time, allocations, output bytes and peak memory. The
  exact procedure, with every pin and hash, is in [the benchmark
  protocol](docs/bench/PROTOCOL.md).

**Correctness first.** Each library reads every other library's output, for
the same random sequences of operations. A mismatch would mean our
specification disagrees with a mainstream implementation, so it would stop the
benchmarks until we understood it.

| Writer ↓ / reader → | roarproof | CRoaring | roaring-rs | Go |
|---|---|---|---|---|
| roarproof | proved (milestone 5) | _tbd_ | _tbd_ | _tbd_ |
| CRoaring | _tbd_ | — | _tbd_ | _tbd_ |
| roaring-rs | _tbd_ | _tbd_ | — | _tbd_ |
| Go | _tbd_ | _tbd_ | _tbd_ | — |

Each cell: mismatches out of _tbd_ sequences (seed _tbd_). We also read the two
[official test files](https://github.com/RoaringBitmap/RoaringFormatSpec/tree/master/testdata)
and write them back byte for byte: _tbd_.

#### 1. Dense intersections

Pairs of bitsets (1,024 words each), synthetic and from the real data.
Nanoseconds per pair of containers:

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, scalar | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roarproof, `Simd` | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roarproof, `asm fn` (AVX2) | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roarproof, `asm fn` (AVX-512 build) | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| CRoaring, AVX2 build | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| CRoaring, default build (AVX-512) | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roaring-rs | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| Roaring for Go | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |

The count column uses each library's count-only call; ours is `and_len`,
which counts without building the result.

**Targets:**

- Within 10% of CRoaring's AVX2 build on every column, with every kernel
  proved against the same contract as the scalar loop.
- Within 10% of CRoaring's default (AVX-512) build on every column, with an
  AVX-512 kernel using `vpopcntq`. Rattle's x86 model has it, but the kernel's
  verdict holds only on processors that have it, so this is a separate build of
  roarproof. CRoaring instead picks its kernel at run time.

**What we found:** _to come._

#### 2. Writing an existing bitmap

`serialize` to the portable format. Output gigabytes per second:

| Implementation | bitset-heavy | array-heavy | run-heavy | real data |
|---|---|---|---|---|
| roarproof | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| CRoaring | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roaring-rs | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| Roaring for Go | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| `memcpy` of the same bytes | _tbd_ | _tbd_ | _tbd_ | _tbd_ |

**Target:** within 10% of `memcpy` on bitset-heavy bitmaps, and within 10% of
the fastest library on the others.

**What we found:** _to come._

#### 3. Building an index

From sorted, distinct IDs to portable bytes. Reading the input twice could
erase the gain, so this is where the design has to prove itself. Nanoseconds
per ID, allocations per bitmap, and output size relative to the smallest:

| Implementation | Input | sparse | dense | run-heavy | real data | allocations | bytes |
|---|---|---|---|---|---|---|---|
| roarproof `encode_sorted` | proved by the caller | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roarproof `encode_sorted_checked` | checked | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roarproof `from_slice` + `serialize` | any order | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| our two-pass encoder in C | trusted | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| CRoaring `roaring_bitmap_of_ptr`, `run_optimize`, `portable_serialize` | any order | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| roaring-rs `from_sorted_iter`, `optimize`, `serialize_into` | checked | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |
| Go `AddMany`, `RunOptimize`, `WriteTo` | any order | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ | _tbd_ |

Rattle's allocator has no counting hook, so roarproof's allocations are the
ones its code makes by design, and every implementation's peak memory is
reported beside them.

**Targets:**

- `encode_sorted` at least 1.5× faster than the fastest library on sparse and
  dense IDs, and at least 5× on run-heavy IDs, where a block without a gap
  costs two reads.
- `encode_sorted_checked` at least 1.2× faster than the fastest library.
- One allocation per bitmap.
- Output never larger than any library's. This one won't be a measurement:
  the encoder's `smallest` clause will prove it.

**What the C port tells us:** if it runs as fast as `encode_sorted`, the gain
comes from the design, which any language could adopt, and the proofs add
safety rather than speed. If Rattle is slower, the gap is what verification
costs here. _To come._

**What we found:** _to come._

[containers]: docs/reports/03-containers.md
[bitmap]: docs/reports/04-bitmap-ops.md
[serial]: docs/reports/05-portable-format.md
[test]: docs/reports/03-containers.md#how-to-check-it
[format]: https://github.com/RoaringBitmap/RoaringFormatSpec#general-layout
[antt]: https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt
[bounds]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#operators-need-proofs
[trust]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md
[simd]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#simd
[asm]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/zlib/README.md#inline-assembly
[go-asm]: https://github.com/RoaringBitmap/roaring/blob/master/popcnt_avx2_amd64.go

## Milestones

1. **Spike:** toolchain on the dev box, and roaring-rs through Rattle's Rust
   dialect. *Done* ([report](docs/reports/01b-dialect-spike-rerun.md)).
2. **Spec:** the set model, container invariants and byte format, in `specs/`.
   *Done*, with fixes from an [independent review](docs/reports/02b-spec-review-fixes.md)
   ([report](docs/reports/02-spec.md)).
3. **Containers:** array, bitset, run, and the conversions between them.
   *Done* ([report][containers]).
4. **Bitmap operations** across every pair of container types. *Done*
   ([report][bitmap]).
5. **Portable format:** validation and round-trip proofs. Go public here.
   *Done* ([report][serial]).
6. **Speed:** SIMD and verified `asm fn` kernels, CRoaring comparisons,
   benchmarks. *In progress* as three tasks:
   [benchmarks](docs/tasks/06a-benchmarks.md) first, then
   [the direct encoder](docs/tasks/06b-direct-encoder.md) and
   [dense kernels](docs/tasks/06c-dense-kernels.md).

## Layout

| Path | Contents |
|---|---|
| [`src/`](src/) | The Rattle implementation and its contracts |
| [`proofs/`](proofs/) | Proofs of those contracts in AnTT |
| `specs/` | The specification, in AnTT |
| `docs/tasks/` | Briefs for agent runs, one per file |
| `docs/reports/` | What each run did, what is still open, and how long it took |
| `experiments/` | Spikes, interop checks, the format's test files, and outside code under its own licence |
| `infra/` | The AWS dev box (a SAM/CloudFormation stack) and the agent runner |
| `AGENTS.md` | Rules for agents working in this repo |

## How to check our claims

Each run's report gives the `bazel` commands that check what it proved, and a
build that exits 0 is the verdict. A verdict that we publish also proves
Rattle's own libraries again, rather than reusing recorded results:

```sh
bazel build --define checked=off //...
```

The compiler that checks the proofs is upstream Rattle at commit `3237c1496`,
as a prebuilt binary, and our setup refuses it unless its SHA-256 is:

```text
f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
```

You don't have to trust our copy. Independent bootstraps of that commit report
the same hash in [anthropics/rattle#13](https://github.com/anthropics/rattle/issues/13),
and you can bootstrap it yourself and compare. Beyond that, you trust what
Rattle's [threat model][trust] lists, and that our [specification](specs/)
says what you need.

## Building

Rattle needs x86-64 Linux with AVX2 and at least 16 GiB of memory. This repo
expects an upstream Rattle checkout next to it, at `../rattle`, pinned to commit
`3237c1496bb7566637d2bacf51c67d8c984d4e56`. See `infra/README.md`.

## License

Apache-2.0, matching Rattle.
