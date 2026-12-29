# roarproof

**A Roaring bitmap library with a machine-checked proof that its answers are
right. It also builds indexes 6 times faster than the C and Rust libraries. Over
all our benchmarks it's 1.4 times as fast as the C library, and level with the
fastest one we know: [Goaring](https://github.com/jpg/goaring), our own in Go.**

Search engines and databases use Roaring bitmaps to answer questions like
"[which boutique manager jobs in Paris are still open?][boutique]" without
reading every row. The answer comes out of intricate, heavily tuned code, and a
single wrong bit puts a wrong row in the results. Tests can only try some of the
possible inputs.

roarproof is written in [Rattle](https://github.com/anthropics/rattle), a
Rust-like language that checks proofs when it builds. Every operation comes with
a proof that it returns exactly what the same operation on a mathematical set
would, for every possible input. The SIMD loops are proved too, and so is the
file format. If a proof fails, the library doesn't build.

You might expect to pay for that in speed. We measured 115 workloads against
[CRoaring](https://github.com/RoaringBitmap/CRoaring) (C),
[roaring-rs](https://github.com/RoaringBitmap/roaring-rs) (Rust),
[Goaring](https://github.com/jpg/goaring) (Go) and
[RoaringBitmap/roaring](https://github.com/RoaringBitmap/roaring) (Go):

| How many times as fast is roarproof? | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring |
|---|---|---|---|---|
| Build an index from sorted IDs | **6.3×** | **6.3×** | 1.0× | **6.5×** |
| Load a file and check it | **1.3×** | **1.6×** | 0.7× | **2.7×** |
| Combine real data sets (`and`, `or`, `xor`, `andnot`, count) | **1.2×** | **1.7×** | 1.0× | **2.5×** |
| Combine dense bitsets | 0.9× | **1.7×** | **1.5×** | **1.9×** |
| Write a bitmap to a file | 0.8× | **1.3×** | 0.9× | **3.1×** |
| **All 115 workloads** | **1.4×** | **1.9×** | 1.0× | **2.9×** |

These are geometric means on one core of an Intel Xeon 8488C, with each library
at its newest release and its fastest build for each workload. Below 1× we're
slower, and [we say where](#where-its-slower).

[Goaring](https://goaring.com) is ours too: a Go library, without proofs, that we
wrote after this one. The two are too close to separate. Goaring is 2% faster over
all 115 workloads, and roarproof is 2% faster if Go's garbage collector, which is
off while we time, stays on.

To build an index at that speed, the calling code has to prove that its IDs are in
order. If we check them instead, we're still 4.3 times faster than the best of
CRoaring, roaring-rs and RoaringBitmap/roaring. Goaring checks them too, and is 1.4 times as
fast as our version that does.

> **Status:** research software. Rattle is an unmaintained research preview for
> x86-64 Linux. Do not use this library in production. If you write Go,
> [Goaring](https://goaring.com) reads and writes the same files, and runs in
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

## What it looks like

Here's the job board in Rattle:

```rattle
let design = RoaringBitmap::from_slice(&[7, 42, 65543]);
let paris = RoaringBitmap::from_slice(&[12, 42, 65543]);
let closed = RoaringBitmap::from_slice(&[65543]);

let open = design.and(&paris).andnot(&closed);
let bytes = open.serialize();

match View::new(&bytes) {
    Some(view) => println!("{} open job, and 42 is one: {}", view.len(), view.contains(42)),
    None => println!("not a valid bitmap file"),
}
```

```text
1 open job, and 42 is one: true
```

`View::new` checks the bytes and then answers from them in place, without
copying them into a bitmap first. The bytes are the
[standard Roaring format][format], so the C, Rust and Go libraries can read them.
The whole program is in [`experiments/readme`](experiments/readme/src/main.rt).

**[Using roarproof](docs/using-roarproof.md)** covers every function, which one to
pick, and how to add the library to a project.

## What's proved

With three container types on each side, an intersection has nine possible
pairings. Here is the whole promise that `and` makes, whichever one it meets:

```rattle
pub fn and(&self, other: &RoaringBitmap) -> RoaringBitmap
    ensures { specs.bitmap_values result ≡ specs.and (specs.bitmap_values self.now) (specs.bitmap_values other.now) }
```

The values of the result are the intersection of the two inputs' values.
`specs.and` is defined in [the set model](specs/Model.antt), a 76-line file
that treats a set as a sorted list of numbers and knows nothing about
containers, words or SIMD. The proofs, written in Rattle's proof assistant
[AnTT][antt], connect that definition to the code.

**[How the proofs work](docs/how-the-proofs-work.md)** follows `and` from that file
down to a SIMD loop, then breaks the loop to show what the build says.

- **Set operations.** `insert`, `remove`, `contains`, `len`, `and`, `or`,
  `andnot`, `xor`, `and_len` and listing the values do exactly what they do on a
  mathematical set of 32-bit integers.
- **Containers.** Arrays stay sorted and hold at most 4,096 values. Runs stay
  sorted, apart and never touching. Changing a container from one type to
  another keeps the set.
- **Files.** What we write reads back as the same bitmap. `deserialize`,
  `validate` and `View` accept a file exactly when
  [the format's specification](specs/Format.antt) does.
- **The smallest file.** `encode_sorted`, which turns sorted IDs straight into a
  file, writes the smallest one that any valid bitmap of those IDs has.

For the job board, the first of those gives us this rule:

```text
id is in the result  ⇔  id is in design AND in Paris AND absent from closed
```

## We tried to break it

**We planted bugs.** An array may hold 4,096 values. We changed one `<` to `<=`,
which would let it hold 4,097, and [the build failed][test]. In
[a later review](docs/reports/06g-borrowed-ideas.md) we planted eight more, such
as missing the last value of a run and reading a run's start as its length. The
build refused all eight.

**We compared answers.** A proof is only as good as its specification, so we
checked ours against the other four libraries. Each one read the others' output for
30,000 random sequences of operations. That's 120,000 bitmaps for each pair of
libraries, with [no mismatches](docs/bench/RESULTS.md#do-the-libraries-agree).
We also read both of the format's official test files and write them back byte
for byte.

**We damaged files.** We fed 25 damaged files to every library's checked reader.
roarproof refuses all 25, and so does Goaring. The usual loaders of the other three
each accept [the same 7](docs/bench/RESULTS.md#damaged-files), with trailing bytes,
a wrong count or a wrong offset. Accepting trailing bytes can be deliberate, for a
reader that takes one bitmap after another from a stream.

## Where the speed comes from

**Building.** The usual way to build an index is to add IDs to a bitmap,
compress it, then write it out. `encode_sorted` skips the bitmap. It goes over
the IDs once to plan the file and once to write each container into its final
place. On our 15 inputs that's 3 to 24 times faster than the best of CRoaring,
roaring-rs and RoaringBitmap/roaring. Goaring's `AppendSorted` skips the bitmap too, and it's a
draw between them: ours is faster on 9 of the 15.

The proofs help here. `encode_sorted` requires its caller to prove that the IDs
are in order, so it never has to check. Given the 65,536 IDs of a full block, it
reads about 20 of them: if the IDs are increasing and the first and last are
65,535 apart, nothing can be missing. For IDs that nobody has vouched for,
`encode_sorted_checked` checks the order first, which takes 1.4 times as long.

Planning the whole file also makes it smaller. A single ID takes 15 bytes, where
the others write 18. On real data our files are up to 9.3% smaller, and
never larger.

**Loading.** `View` checks a file and reads it where it is. That's the fastest
way to open 7 of our 15 inputs. To open every bitmap in a real data set and
intersect two of them, it's the fastest on 6 of 12 sets, by up to 2.9 times.
Goaring's `Open` is the fastest on the other 6.

**Combining.** The SIMD loops count bits while they write the result, and
sparse sets skip ahead instead of stepping through every value. Many of these
ideas come from the other libraries. The code and proofs are our own. Rattle
asks for a proof that every index is [in bounds][bounds], so the compiled code
doesn't have to check.

**What did the proofs cost?** We ported the encoder to C, without proofs, to find
out. Ours takes 1.04 times as long as the C version, on average. The speed comes
from the design, and having it proved costs about 4%.

## Where it's slower

- **Loading.** Goaring is 1.4 times as fast on average, and ahead on 14 of our 15
  inputs. Loading a file into a bitmap of our own is the fastest way on none.
- **Counting an intersection in the cache.** CRoaring's AVX-512 loop is 3.2 times
  faster than our default build, and Goaring's is 2.9 times faster.
- **Large, mixed data sets.** On `census-income` and `weather_sept_85` the best
  library, usually Goaring, is 1.8 to 3 times faster at set operations. On
  `census1881` CRoaring counts intersections 2.9 times faster.
- **Writing.** The best library is 1.3 times faster on average, and up to 2.3
  times on bitmaps made of runs.
- **Changing a bitmap in place.** The other libraries can, and we always build a
  new one. If their in-place calls count, `andnot` is 1.9 times slower here than
  the best of them. Our lead over CRoaring across all 115 workloads drops from
  1.4 to 1.2 times. Goaring can also write a result over an earlier one, which
  saves it 20 to 37% of its time. We don't count that.

Taking the best rival on every single workload, roarproof is faster on 44 of the
115 and takes 1.15 times as long on average (1.23 if in-place calls count). Goaring
is the fastest on 46 and CRoaring on 23. Before Goaring joined, we took 0.74 times
as long as the best rival. We've only measured one machine, an Intel CPU with
AVX-512.

Each library uses its own default allocator. On `census1881` that costs CRoaring
half of its time in `or`, `xor` and `andnot`, because glibc keeps handing
memory back to the system. Without that we'd be 1.4 to 1.9 times faster there, not
2.8 to 3.8. [The results](docs/bench/RESULTS.md#1-dense-intersections) explain it, and
[the overall figure](docs/bench/RESULTS.md#memory-managers) barely changes.

[The full results](docs/bench/RESULTS.md) have every table, and
[the protocol](docs/bench/PROTOCOL.md) says exactly how we measured.

## How much code is it?

The other libraries do more than roarproof: ranges, rank and select, in-place
operations, several processors. So we counted the code they use for the
operations that roarproof has, and then the whole of each 32-bit library.

| | Same operations: lines | Tokens | Whole library: lines | Tokens |
|---|---|---|---|---|
| **roarproof** | 4,095 | 30,500 | 4,289 | 31,500 |
| RoaringBitmap/roaring | 4,579 | 28,000 | 12,173 | 76,700 |
| CRoaring | 6,700 | 48,200 | 20,155 | 157,100 |
| roaring-rs | not counted | not counted | 6,610 | 53,400 |

The code that runs is about the size of RoaringBitmap/roaring's and less than two thirds of
CRoaring's. We haven't counted Goaring. The proof is where the work went:
**24,869 lines** of contracts, specifications and proofs, or nearly six for every
line of code. None of it is in the compiled program. [How we counted](docs/code-size.md) has the details.

## What you have to trust

You don't have to trust our code or our proofs, since the build checks them. You
do have to trust:

- **The specification.** Read [`specs/`](specs/) and the contracts in
  [`src/`](src/), and decide whether they say what you need. An
  [independent review](docs/reports/02b-spec-review-fixes.md) of ours found
  problems, which we fixed.
- **Rattle.** Its [threat model][trust] lists what its guarantees rest on,
  including the compiler's front end, the proof checker and the model of the
  processor.
- **Your data.** We can prove that a closed job is left out of the results. We
  can't prove that somebody marked it as closed.

The proofs say what a function returns. Only `new`, `len`, `is_empty` and the
bitmap's `contains` are also proved to finish. For the others, we haven't proved
that they always finish or that memory never runs out.

## Check it yourself

Rattle needs x86-64 Linux with AVX2 and at least 16 GiB of memory. Put an
upstream Rattle checkout next to this one, at `../rattle`, at commit
`3237c1496bb7566637d2bacf51c67d8c984d4e56` ([setup](infra/README.md)). Then
check every proof, including those of Rattle's own libraries:

```sh
bazel build --define checked=off //...
```

It takes about five minutes on 8 vCPUs. If it exits 0, your machine has checked
everything that this page calls proved.

We use a prebuilt copy of the Rattle compiler, and our setup refuses it unless
its SHA-256 is:

```text
f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
```

Independent bootstraps of that commit report the same hash in
[anthropics/rattle#13](https://github.com/anthropics/rattle/issues/13), and you
can bootstrap it yourself and compare.

## Why I built this

I run [Cerulean](https://ceruleanjobs.com), a job search site for the luxury
industry, and Roaring bitmaps are the foundation of its search. The index keeps a
set of matching jobs for each word, brand, city and department, and a search
combines those sets to find the jobs you asked for. Today that's
[Goaring](https://github.com/jpg/goaring), the Go library that I wrote after this
one, inside [Goardex](https://github.com/jpg/goardex), the search library that
Cerulean uses.

So both halves of this project matter to me. Faster bitmaps mean faster searches,
and a wrong bit means that somebody sees a job that isn't there, or misses one
that is.

I hope to move Cerulean to roarproof once Rattle and the tools around it have
matured. Rattle is still a research preview, and it needs to support ARM too,
since Cerulean's search runs on AWS Graviton.

## Around the repository

| Path | Contents |
|---|---|
| [`docs/using-roarproof.md`](docs/using-roarproof.md) | Every function, with examples |
| [`docs/how-the-proofs-work.md`](docs/how-the-proofs-work.md) | One proof from start to finish, for people new to Rattle |
| [`src/`](src/) | The library and its contracts |
| [`specs/`](specs/) | The specification: sets, containers and the file format |
| [`proofs/`](proofs/) | The proofs |
| [`docs/reports/`](docs/reports/) | What each step of the work proved, and how to check it |
| [`docs/tasks/`](docs/tasks/) | The briefs for those steps, one per agent run |
| [`docs/bench/`](docs/bench/) | Benchmark results, raw data and protocol |
| [`experiments/`](experiments/) | Example programs, benchmark harnesses, checks against the other libraries, and outside code under its own licence |
| [`infra/`](infra/) | The AWS machine and the agent runner |

## License

Apache-2.0, matching Rattle.

[boutique]: https://ceruleanjobs.com/search/?department=retail-operations&location=paris&query=boutique+manager
[test]: docs/reports/03-containers.md#how-to-check-it
[format]: https://github.com/RoaringBitmap/RoaringFormatSpec#general-layout
[antt]: https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt
[bounds]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#operators-need-proofs
[trust]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md
