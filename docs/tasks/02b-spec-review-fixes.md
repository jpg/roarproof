# Task 02b: fixes to the spec from its review

Time box: 4 hours. Report: `docs/reports/02b-spec-review-fixes.md`.

Task 02 wrote the spec (`docs/reports/02-spec.md`). An independent reviewer
then read it against the Roaring format spec, and each finding below was
checked by hand. The reviewer found no error in `specs/Model.antt` or
`specs/Containers.antt`, so don't change their definitions. These fixes are
in `specs/Format.antt` and `specs/Lemmas/`.

Read `specs/Format.antt` and `specs/Lemmas/Examples.antt` first, and the format
spec's sections "4. Container storage" and "Recommended limit on the number of
runs" (curl `https://raw.githubusercontent.com/RoaringBitmap/RoaringFormatSpec/e7b5d62c8c0535b469a5831b392c3d8bc7c7dfba/README.md`).

## 1. The encoder follows the writer limit on runs

**The problem.** `encode` writes every run container as it is, but the format
spec says "Implementations should not produce run containers with more than
2047 runs." Because of that, `offset_bytes` can be asked to write a position of
`2 ^ 32` or more, and `le_bytes 4` silently drops the high bits. Example: 32,767
containers (keys 0 to 32,766), each the 32,768 runs `(0,0), (2,0), …,
(65534,0)`. Every container is `RunsOk`; the last one starts at
`2 ^ 32 + 69624`, so its offset is written as 69,624 and `decode` refuses the
buffer. `EncodeIsValid` survives only by its size hypothesis, and that
hypothesis is also stricter than needed (only start positions are stored). The
task 02 report's claim that `decode (encode bm) ≡ Some bm` for every
well-formed `bm` is false.

**The fix.**

- Define `WriterForm : Bitmap → Type 0`: every run container has at most 2,047
  runs.
- Define `normalize : Bitmap → Bitmap`. It replaces each run container of more
  than 2,047 runs by an array container of the same values if there are at most
  4,096 of them, and otherwise by a bitset container of the same values. Leave
  every other entry as it is. You need a definition that builds the 1,024 bitset
  words from a list of 16-bit values; make it compute, so that examples check
  by `refl`.
- `encode bm` writes `normalize bm`, with everything else unchanged. Don't add
  the format spec's other, looser advice ("More generally, a run container is
  only worthwhile if …"): only the 2,047 limit.
- Restate the milestone-5 statements, again as `abbrev pub … : Type 0` with no
  proof:
  - `EncodeIsValid`: for every `bm` with `BitmapOk bm`, `encode bm` is valid and
    decodes to a bitmap with the same `bitmap_values`. No size hypothesis.
  - `EncodeIsExact`: for every `bm` with `BitmapOk bm` and `WriterForm bm`,
    `decode (encode bm) ≡ Some bm`.
  - `DecodeIsWellFormed`: unchanged.
- Prove, if you can within the time box: `normalize` keeps `bitmap_values` and
  `BitmapOk`; `normalize bm ≡ bm` when `WriterForm bm`; and `normalize bm` is
  in `WriterForm`. If the bitset part takes too long, prove the rest, state the
  bitset lemma as an `abbrev pub … : Type 0`, and say so in the report.
- Rewrite the comments on the statements so that they say why no size
  hypothesis is needed any more: with at most 2,047 runs, every container takes
  at most 8,192 bytes, so every start is below `2 ^ 32`. Give the arithmetic.

## 2. Examples that don't check the encoder against the decoder

- **Bitset, by hand.** `bitset_round_trip` checks only `decode (encode …)`, so
  an encoder and a decoder that were wrong the same way would still agree. Add
  a fixture built from literal bytes and `copies`: the 16 header bytes
  `3a 30 00 00 01 00 00 00 07 00 00 10 10 00 00 00`, then 512 bytes `ff`, one
  byte `01` and 7,679 bytes `00` (8,208 bytes in all). Check both
  `decode fixture ≡ Some bitset_bitmap` and `encode bitset_bitmap ≡ fixture`.
  Check the bytes yourself against the format spec before you trust them.
- **Run cookie with an offset header.** Add a hand-written buffer with four
  containers, at least one of them a run container, so that the offset header
  appears with SERIAL_COOKIE. Explain each byte in a comment, and check decode
  and encode against it.
- **Normalization.** Add a small example: `[(0, run [(0,0), (2,0), …,
  (4094,0)])]` (2,048 runs) encodes as an array container of the 2,048 even
  values from 0 to 4,094. Build the list with a helper.
- **Not a byte.** `not_a_byte` would still fail without the byte check, because
  the 256 makes the container count too large. Replace it with
  `[58,48,0,0, 1,0,0,0, 0,0,0,0, 16,0,0,0, 256,0]`, which is refused, and its
  valid counterpart ending in `0,1`, which decodes to the array `[256]`.

## 3. Touching runs: keep the strict reading, record why

Keep `runs_ok_b` and `RunsOk` as they are. In the `READING:` comment on
`run_container`, add that CRoaring, roaring-rs and the Java library all reject
touching runs when they validate a buffer. CRoaring's message is "run start
equal to last end, should have combined" (`src/containers/run.c` at commit
`878e4bf8`); roaring-rs rejects a start at or before the previous end plus one
(`roaring/src/bitmap/serialization.rs` at `59b85667`); Java's
`RunContainer.validate` does the same (at `f0995715`).

## Rules for this task

- `bazel build //...` exiting 0 is the verdict, as always.
- Keep every existing lemma. If a change to `encode` breaks an example, fix the
  example's expected bytes only when the format spec says the new bytes are
  right, and say which examples changed in the report.
- Don't touch `src/`, `infra/` or `experiments/`.

## The report must also answer

- What `normalize` and the bitset builder look like, and why.
- Which lemmas are proven and which are only stated, with the exact `bazel`
  command.
- Which examples changed, and why.
- Correct, in its own section, the claim in `docs/reports/02-spec.md` that the
  encoder and decoder are exact inverses on every well-formed bitmap.
