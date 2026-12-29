# How much code it takes

Counted on 2026-12-21, at the versions we benchmarked then: roarproof `609282e`,
CRoaring v5.7.1, roaring-rs 0.12.0 and RoaringBitmap/roaring
([RoaringBitmap/roaring](https://github.com/RoaringBitmap/roaring)) v2.34.0. We haven't
counted [Goaring](https://github.com/jpg/goaring), which joined the benchmark later.

A **line** is a line with code on it: blank lines and comments don't count. A
**token** is a name, a number, a string or an operator, as a compiler would split
the code. These aren't a language model's tokens.

## The code that runs

| | Files | Lines | Tokens |
|---|---|---|---|
| **roarproof**, without contracts | 13 | 4,289 | 31,480 |
| roaring-rs, 32-bit | 21 | 6,610 | 53,357 |
| RoaringBitmap/roaring, 32-bit | 47 | 12,173 | 76,747 |
| CRoaring, 32-bit | 45 | 20,155 | 157,089 |

These are whole libraries without tests, benchmarks, fuzzers or their 64-bit
bitmaps. They include declarations, and the code for every processor each
library supports. RoaringBitmap/roaring's figure includes 1,913 lines of assembly.

**The other libraries do more.** They have ranges, rank and select, in-place
operations and more kinds of iterators, and some have parallel or lazy
operations. So the table above says little about how compact each one is.

## The code for the same operations

This counts only the functions that a program needs if it calls what roarproof
offers and nothing else: add, remove, contains, count, maximum, list the values,
build from a slice, `and`, `or`, `xor`, `andnot`, count an intersection, run
compression, write, load with checks, and open in place.

| | Functions | Lines | Tokens |
|---|---|---|---|
| **roarproof** | 278 | 4,095 | 30,523 |
| RoaringBitmap/roaring | 286 | 4,579 | 27,953 |
| CRoaring | 312 | 6,700 | 48,196 |

- **roarproof:** every function in `src/`. That includes the direct encoder (292
  lines), which the others have no counterpart to.
- **CRoaring:** we compiled it for x86-64 without optimisation, linked it with
  unused functions removed, and counted the source of those that were left. The
  figure leaves out 32 bitset functions made by macros, so it's a little low.
- **RoaringBitmap/roaring:** we followed the calls from a small program, using Go's own
  call-graph analysis (`golang.org/x/tools/go/callgraph/rta`) for `linux/amd64`.
  It includes 1,089 lines of assembly, and leaves out methods that only `fmt` or
  reflection could reach.
- **roaring-rs:** not counted this way.

## The proof

| | Files | Lines | Tokens |
|---|---|---|---|
| Contracts in `src/` | | 735 | 10,888 |
| `specs/`: definitions, and theorems about the encoder's plan | 14 | 1,954 | 32,265 |
| `specs/Lemmas/` | 32 | 6,306 | 121,351 |
| `proofs/` | 50 | 15,874 | 298,989 |
| **All of it** | | **24,869** | **463,493** |

That's 5.8 lines, or 14.7 tokens, for each one of code that runs. The definitions
that say what a set is are in [`specs/Model.antt`](../specs/Model.antt), 76 lines
with comments. The file format's are in
[`specs/Format.antt`](../specs/Format.antt), 459 lines.
