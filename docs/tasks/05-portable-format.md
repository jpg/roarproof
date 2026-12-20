# Task 05: the portable format, proved

Time box: 6 hours. Report: `docs/reports/05-portable-format.md`.

Start from `main` with task 04 merged. This is milestone 5 in `README.md`:
serialization in the Roaring portable format, validation, and the round-trip
proofs.

## Read first

1. The reading list in `CLAUDE.md`, and the `rattle` and `antt` skills.
2. `docs/reports/02-spec.md`, `docs/reports/02b-spec-review-fixes.md` (above
   all "What the next run should do first"), `03-containers.md` and
   `04-bitmap-ops.md`.
3. `specs/Format.antt` in full, and the format spec it follows (curl
   `https://raw.githubusercontent.com/RoaringBitmap/RoaringFormatSpec/e7b5d62c8c0535b469a5831b392c3d8bc7c7dfba/README.md`).

## Rules

The rules of tasks 03 and 04 hold: plain Rattle in `//:roarproof`, written
from scratch; the spec's definitions are fixed (add lemmas and helper
definitions in new files); `bazel build //...` exits 0 at every commit, with
unfinished parts kept out of the build; never `unproved`, `proved = False` or
`axioms`; `bazel build //:roarproof` to check spec lemmas, since `.dev` skips
`specs/`.

## Part A: the three theorems

`specs/Format.antt` states `EncodeIsExact`, `EncodeIsValid` and
`DecodeIsWellFormed` as types. Prove them, in new files under `specs/Lemmas/`,
as `pub` lemmas with those types. `exact_gives_valid` already turns
`EncodeIsExact` into `EncodeIsValid`.

1. **Readers against writers.** For values in range, each reader reads back
   what the matching writer wrote, and leaves the rest: `u16 (le_bytes 2 v ++
   rest) ≡ Some (v, rest)` when `v < 2 ^ 16`, and likewise `u32`, `u64`,
   `many` over `all_le_bytes`, `pair16` over `runs_bytes`, and the run flags
   (`take n (all_bits (flag_bytes ((n + 7) / 8) flags)) ≡ flags` when
   `length flags ≡ n`).
2. **Tests against predicates.** `ascending_b xs ≡ true` iff `Ascending xs`,
   and `runs_ok_b rs ≡ true` iff `RunsOk rs` (the bridge that the task 02
   report mentions).
3. **`DecodeIsWellFormed`.** Each container reader yields a `ContainerOk`,
   non-empty container, and `parse` checks the keys.
4. **`EncodeIsExact`.** For `BitmapOk` and `WriterForm` bitmaps, `decode
   (encode bm) ≡ Some bm`. The arithmetic for why every offset fits in 32 bits
   is in the comment above the statements: every container takes at most 8,192
   bytes, there are at most 65,536 containers (`length_between` on the
   ascending 16-bit keys), and so `le_bytes 4` never drops a bit of an offset.
5. **`EncodeIsValid`**, from the above by `exact_gives_valid`.

If one of them won't go through in the time, prove the others, keep the
statement, and say exactly which step is open and why.

## Part B: the code

On `RoaringBitmap`, from task 04:

- `serialized_size(&self) -> usize`, with
  `result ≡ length (specs.encode self.now)`.
- `serialize(&self) -> Vec<u8>`, with `result ≡ specs.encode self.now`. The
  bitmap is in `WriterForm` by its invariant, so by `normalize_id` the code can
  write it as it is, with no normalization.
- `deserialize(bytes: &[u8]) -> Option<RoaringBitmap>`, with: `None` exactly
  when `specs.decode bytes.now ≡ None`, and `Some r` exactly when
  `specs.decode bytes.now ≡ Some d` with `r ≡ specs.normalize d`. A buffer may
  hold run containers of more than 2,047 runs, which readers must accept, so the
  result is normalized to keep `WriterForm`.
- `validate(bytes: &[u8]) -> bool`, with `result ≡ true` exactly when `decode`
  succeeds. It allocates nothing.

Mirror the spec: one function per spec reader (`u16`, `u32`, the header, the
descriptive header, the offset header, each container), each proved to return
what its reader returns on the bytes that are left. Part A's lemmas, above all
`DecodeIsWellFormed`, give the facts that building a `RoaringBitmap` from
decoded entries needs.

## Part C: the official test files

The format spec ships two files, written by the Java library, in
`testdata/` at the commit above: `bitmapwithoutruns.bin` (72,616 bytes) and
`bitmapwithruns.bin` (48,056 bytes). Its `testdata/README.md` says how they were
made: all multiples of 1,000 in [0, 100,000), all multiples of 3 in [300,000,
600,000), and all values in [700,000, 800,000).

1. Copy both files and the spec repository's `LICENSE` (Apache-2.0) into
   `experiments/format-testdata/`, as `CLAUDE.md` asks of copied files.
2. Add a `rattle_binary` at `experiments/interop/` that reads a file on
   standard input, and checks three things:
   - `deserialize` accepts it;
   - its values are exactly those of a bitmap built with `insert` from the
     rule above;
   - `serialize` of it gives back the file byte for byte.

   Run it on both files with `bazel run`, and put the output in the report.
3. Work out for yourself, before you trust it, what each file should hold. My
   reading: 200,100 values in 11 containers, with keys 0, 1 and 4 to 12; arrays
   at keys 0, 1 and 9; bitsets at 4 to 8; and at 10 to 12, bitsets in one file
   and one run each in the other. That reading gives exactly the two file
   sizes. If the bytes don't round-trip, report the first byte that differs and
   why: it would mean that our encoder and Java's disagree.

## Part D, if there is time: reading a validated buffer in place

The README's claim for the format is that a validated buffer can then be read
with no further checks. Show it with a borrowed view: a type over `&[u8]` with
the ghost invariant that `decode` succeeds on its bytes, made only by a
validation that succeeds, and with `contains(x: u32) -> bool`. It finds the
key in the descriptive header, jumps to its container through the offset
header, and reads the container in place, allocating nothing. Its contract:
`result ≡ specs.bitmap_contains d x`, where `d` is the decoded bitmap. Where
there is no offset header (run cookie and fewer than four containers), walk the
containers.

## The published verdict

Milestone 5 is where the repository may go public, so end with the verdict
that `infra/README.md` ("Trust") describes: once, after the last commit, run
`bazel build --define checked=off //...`, which proves Rattle's own libraries
again instead of reusing recorded results. Give its exit status and time in
the report.

## Not in this task

Making the repository public: that is the owner's decision. The 64-bit
extension of the format.

## The report must also answer

- What is proven, with the exact `bazel` command, and what is kept out of the
  build.
- The published verdict: `bazel build --define checked=off //...`, its exit
  status and its time.
- The output of the interop binary on both files.
- Which proofs were the hard part, and what they cost: proof runs, a typical
  run's time, and the longest one.
- Anything in `specs/Format.antt` that turned out wrong or awkward to prove
  against. Don't change it: describe it.
- What milestone 6 should do first.
