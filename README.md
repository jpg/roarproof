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

- **Machine:** one core of an AWS `m7i.2xlarge` (Intel Xeon Platinum 8488C), Amazon
  Linux 2023. It has AVX-512, which Rattle doesn't target, so CRoaring is
  measured twice: built for AVX2 only, and with its defaults.
- **Implementations,** each pinned by version and hash:

  | Implementation | Version | Checked by |
  |---|---|---|
  | roarproof (Rattle, `o3`) | this repository, task 06a's final commit (Rattle `3237c1496`) | machine-checked proofs |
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
| roarproof | proved (milestone 5); 0 | 0 | 0 | 0 |
| CRoaring | 0 | — | 0 | 0 |
| roaring-rs | 0 | 0 | — | 0 |
| Go | 0 | 0 | 0 | — |

Each cell: mismatches out of 30,000 sequences (10,000 with seed 20261220 and
20,000 with seed 1), or 120,000 result bitmaps. We also read the two
[official test files](https://github.com/RoaringBitmap/RoaringFormatSpec/tree/master/testdata)
and write them back byte for byte: all four do. Details are in
[the task 06a report](docs/reports/06a-benchmarks.md#cross-reading-part-3).

#### 1. Dense intersections

Pairs of bitsets (1,024 words each), synthetic and from the real data.
Nanoseconds per pair of containers:

| Implementation | `and` | `and` count | `or` | `xor` | `andnot` |
|---|---|---|---|---|---|
| roarproof, scalar (before task 06c) | 760 (444) | 474 (235) | 760 (444) | 762 (445) | 764 (490) |
| **roarproof, `Simd`** | 823 (**251**) | 512 (187) | 825 (252) | 830 (253) | 828 (252) |
| roarproof, `asm fn` (AVX-512 build) | 830 (253) | 452 (74) | 825 (239) | 831 (239) | 826 (242) |
| CRoaring, AVX2 build | 924 (374) | 497 (162) | 848 (316) | 873 (318) | 864 (314) |
| CRoaring, default build (AVX-512) | 2,701 (275) | 455 (60) | 2,623 (241) | 2,621 (243) | 2,624 (239) |
| roaring-rs | 2,630 (780) | 689 (686) | 2,620 (781) | 2,626 (775) | 2,625 (778) |
| roaring-rs, x86-64-v3 | 2,235 (338) | 460 (216) | 2,229 (342) | 2,232 (337) | 2,236 (340) |
| Roaring for Go | 1,439 (1,014) | 464 (65) | 1,231 (977) | 1,438 (1,039) | 1,443 (1,035) |

Each cell gives two figures:

- **Outside the parentheses:** 256 pairs from two synthetic sets of
  `[0, 2^24)` with p = 1/2, 2 MiB each. This workload is bound by memory.
- **In parentheses:** one pair, which stays in the cache, so it compares the
  kernels.

The CPU is a Xeon Platinum 8488C, and each figure is the median of 7 passes.
The minimum and maximum are in `docs/bench/results-06c/review/`. CRoaring's and
Go's x86-64-v3 builds are within 4% of the rows shown. No AVX2 `asm fn` was
written: `Simd` already beats CRoaring's AVX2 build wherever a result is built.

The count column uses each library's count-only call; ours is `and_len`,
which counts without building the result.

**Targets:**

- Within 10% of CRoaring's AVX2 build on every column, with every kernel
  proved against the same contract as the scalar loop.
- Within 10% of CRoaring's default (AVX-512) build on every column, with an
  AVX-512 kernel using `vpopcntq`. Rattle's x86 model has it, but the kernel's
  verdict holds only on processors that have it, so this is a separate build of
  roarproof. CRoaring instead picks its kernel at run time.

**What we found** (task 06c, pinned rerun at review):

- **Building a result in the cache** (`and`, `or`, `xor`, `andnot`): 1.8–1.9×
  faster than our scalar code, 20–33% faster than CRoaring's AVX2 build, and
  within 6% of its AVX-512 build.
- **Counting in the cache:** the `Simd` kernel is 15% behind CRoaring's AVX2
  build and 3.1× behind its AVX-512 one. Our AVX-512 build is 1.2× behind.
- **On 256 pairs,** a workload bound by memory, we lead every library on the
  four operations that build a result, and are 13% behind on the count (level
  in the AVX-512 build). But the new kernels are 8–9% *slower* there than the
  scalar loops they replaced. Task 06f
  [found why](docs/reports/06f-run-and-mixed-kernels.md#the-06c-loose-end): the
  count waits on eight vectors of loads at a time, which costs more when they
  come from memory. A shorter chain wins most of it back, but is 9% slower in
  the cache.
- **The targets:** both are met on every column but the count in the cache.

#### 2. Writing an existing bitmap

`serialize` to the portable format. Output gigabytes per second:

| Implementation | bitset-heavy | array-heavy | run-heavy | real data |
|---|---|---|---|---|
| roarproof | 14.5 | 8.08 | 6.63 | 7.20 |
| CRoaring (AVX2 build / default build) | 16.5 / 16.4 | 8.46 / 8.56 | 11.6 / 11.9 | 8.05 / 7.72 |
| roaring-rs | 15.8 | 9.67 | 2.16 | 6.21 |
| Roaring for Go | 3.52 | 2.18 | 1.31 | 2.61 |
| `memcpy` of the same bytes | 17.4 | 16.5 | 51.1 | 14.3 |

Before task 06d roarproof wrote 1.1, 2.4, 1.3 and 1.5. Each library's
x86-64-v3 build is within 7% of its row, except on run-heavy bitmaps, where
roaring-rs reaches 2.70. The runs are in `docs/bench/results-06d/review/`.

**Target:** within 10% of `memcpy` on bitset-heavy bitmaps, and within 10% of
the fastest library on the others.

**What we found** (task 06d, pinned rerun at review):

- **Writing is 2.9× faster than it was,** over the 15 inputs. `serialize` now
  copies each container's body a vector at a time. It takes 1.29× the fastest
  library's time (geometric mean), from 3.7×.
- **Close, but the target is missed:** we write 17% fewer bytes a second than
  `memcpy` on bitsets, and 16% fewer than the fastest library on arrays and 11%
  fewer on real data.
- **Run-heavy bitmaps are the gap left,** at 1.9× (2.1× on census-income_srt).
  CRoaring keeps its runs in memory as the format's bytes and copies them.
  Ours converts each pair, and walks the runs once more for the count that
  the header needs.
- **The output is the same:** every library writes identical bytes for every
  input.

#### 3. Building an index

From sorted, distinct IDs to portable bytes. Reading the input twice could
erase the gain, so this is where the design has to prove itself. Nanoseconds
per ID, allocations per bitmap, and output size relative to the smallest:

| Implementation | Input | sparse | dense | run-heavy | real data | allocations | bytes |
|---|---|---|---|---|---|---|---|
| roarproof `encode_sorted` | proved by the caller | **0.975** | **0.758** | **0.939** | **0.602** | n/a (by design: the plan's `Vec` and the output, reserved once) | smallest (proved) |
| roarproof `encode_sorted_checked` | checked | 1.16 | 1.02 | 1.44 | 0.868 | the same | smallest (proved) |
| roarproof `from_slice` + `run_optimize` + `serialize` | any order | 6.01 | 6.00 | 8.34 | 7.78 | n/a (by design: a `Vec` per container) | +0 synthetic, up to +9.3% real |
| our two-pass encoder in C | trusted | 0.889 | 0.843 | 1.06 | 0.617 | 1 | the same as `encode_sorted` |
| CRoaring `roaring_bitmap_of_ptr`, `run_optimize`, `portable_serialize` | any order | 5.53 | 3.91 | 3.81 | 4.09 | 703,546 / 5,898 / 25,612 | +0 synthetic, up to +9.3% real |
| roaring-rs `from_sorted_iter`, `optimize`, `serialize_into` | checked | 5.44 | 3.04 | 3.11 | 3.54 | 457,203 / 3,336 / 19,103 | +0 synthetic, up to +9.3% real |
| Go `AddMany`, `RunOptimize`, `ToBytes` | any order | 6.38 | 3.44 | 3.38 | 3.83 | 522,804 / 4,131 / 19,496 | +0 synthetic, up to +9.3% real |

In this table:

- CRoaring is its AVX2 build; its default build is within 2%.
- Allocations are per bitmap, for sparse / dense / run-heavy.
- Times are from task 06d's review (`docs/bench/results-06d/review/`), medians
  of 7 passes, pinned to one core.
- "+0" means no byte more than the smallest output. On the real data sets
  every library writes the same bytes as our `from_slice` path, and the
  encoder's files are smaller: by 7 bytes on weather_sept_85, up to 23,359
  bytes (8.7%) on dimension_003 and 9.3% on dimension_008.
- Go writes with `ToBytes`, as the protocol says.
- Peak memory, one process per input (sparse / dense / run-heavy, in MB,
  including the loaded input):

  | Implementation | sparse | dense | run-heavy |
  |---|---|---|---|
  | CRoaring | 90 | 40 | 142 |
  | roaring-rs | 97 | 68 | 265 |
  | Go | 184 | 69 | 267 |
  | roarproof | 113 | 82 | 263 |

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
costs here. Until task 06d the C port was 1.76× faster on dense IDs, in one
container writer. Now the two are level over the 15 inputs (geometric mean
1.00). `encode_sorted` is 10% faster on dense IDs, and takes twice as long on
dimension_003 and dimension_008, sets of many tiny bitmaps. So the gain is the
design's, and the proofs cost no speed overall.

**What we found** (tasks 06b and 06d):

- **The encoder is the fastest on every input.** Against every build of every
  library, the x86-64-v3 ones included, `encode_sorted` is 2.8× (wikileaks-noquotes)
  to 22× (dimension_008) faster: 3.9× on dense IDs, 5.5× on sparse, 3.3× on
  run-heavy and 5.7× on real data. `encode_sorted_checked` is 2.1–4.6× faster
  on those four.
- **The targets:** met on sparse and dense IDs and for the checked version.
  Missed on run-heavy IDs (3.3× against 5×), and on allocations: the plan's
  `Vec` grows as pass 1 goes, beside the one output buffer. Never larger is proved by its `smallest` clause.
- **Our generic path** (`from_slice`, `run_optimize`, `serialize`) is still
  1.2–2.5× slower than the fastest library.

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
   benchmarks. *In progress:* [benchmarks](docs/tasks/06a-benchmarks.md),
   [the direct encoder](docs/tasks/06b-direct-encoder.md),
   [dense kernels](docs/tasks/06c-dense-kernels.md),
   [block writes](docs/tasks/06d-writing.md),
   [array kernels](docs/tasks/06e-array-kernels.md),
   [runs and mixed pairs](docs/tasks/06f-run-and-mixed-kernels.md), and
   [techniques the other libraries use](docs/tasks/06g-borrowed-ideas.md) are
   done. Under way:
   [the final measurement](docs/tasks/06h-final-measurement.md).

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
