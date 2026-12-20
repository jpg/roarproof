<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 02b, fixes to the spec from its review

**Status: done.** All three parts of the brief are in. Every lemma the brief asks for is proven, including the bitset part. The three milestone-5 statements are stated and not proved, as the brief says. No file has a hole, `axioms`, `unproved` or `proved = False`.

## How to check it

```
bazel build //...            # exits 0
bazel build //:roarproof     # the crate and its spec alone: exits 0
```

To make sure that the build really checks the new text, I added three false items, one at a time: `encode [] ≡ []` in `Examples.antt`, a wrong word in `triple_runs_normalize`, and `normalize [] ≡ [(0, array [])]` in `Normalize.antt`. `bazel build` refused each one with a type mismatch, and I then removed it. I also checked that `bazel run //:roarproof.dev` prints "passes its trial" in 0.3 s without checking the specs, so it gives no evidence here.

## What changed

| File | Change |
|---|---|
| `specs/Format.antt` | `max_runs`, `ContainerWriterForm`, `WriterForm`; the bitset builder `pack_word`, `pack_words`, `to_bitset`; `normalize_runs`, `normalize_container`, `normalize`; the old encoder renamed `write`, and `encode bm = write (normalize bm)`; `EncodeIsValid` without its size hypothesis, the new `EncodeIsExact`, and `DecodeIsWellFormed` as before; the comment on the statements; the `READING:` comment on `run_container` |
| `specs/Lemmas/Normalize.antt` | New. The lemmas about `normalize` and `to_bitset` |
| `specs/Lemmas/Examples.antt` | New examples (see below); `not_a_byte` replaced |
| `specs/Lemmas.antt` | `pub mod Normalize` |

I didn't change `specs/Model.antt` or `specs/Containers.antt`, and didn't touch `src/`, `infra/` or `experiments/`. Every existing lemma is still there.

## `normalize` and the bitset builder

```antt
abbrev pub normalize_runs : List (ℕ × ℕ) → Container
normalize_runs rs =
    cond (leb (length rs) max_runs) (run rs)
      (let vs = runs_values rs in cond (leb (length vs) 4096) (array vs) (bitset (to_bitset vs)))

normalize_container (array vs) = array vs
normalize_container (bitset ws) = bitset ws
normalize_container (run rs) = normalize_runs rs

normalize [] = []
normalize (e ∷ rest) = (e.0, normalize_container e.1) ∷ normalize rest
```

`max_runs = 2047`. A run container keeps its runs if it has at most 2,047. Otherwise its values become an array container if there are at most 4,096 of them, else a bitset container. Arrays and bitsets are left alone. As the brief asks, the spec's looser "only worthwhile if …" advice is not followed, and the `READING:` comment says so.

The bitset builder:

```antt
pack_word base zero vs = 0
pack_word base (suc n) vs = cond (contains vs base) 1 0 + 2 * pack_word (suc base) n vs

pack_words base zero vs = []
pack_words base (suc n) vs =
    pack_word base 64 (filter (λ v. ltb v (base + 64)) vs)
    ∷ pack_words (base + 64) n (filter (λ v. leb (base + 64) v) vs)

to_bitset vs = pack_words 0 1024 vs
```

Why it is built this way:

- **`pack_word` follows `word_values` step for step.** `word_values` reads bit 0 as `w % 2` and goes on with `w / 2`. `pack_word` builds `c + 2 * p` with `c` either 0 or 1. So one step of the proof is just `(c + 2p) % 2 = c` and `(c + 2p) / 2 = p` (lemma `word_step`, by `omega`). By induction, `word_values base (pack_word base n vs) n ≡ filter (contains vs) (interval base n)`. This needs no hypothesis on `vs`.
- **The two filters are only there for speed.** Each word looks only at the values below its end, and passes on only those at or above it. A word then scans at most 64 values, not the whole list. Both filters keep every value that a word stands for, so the proof only needs `filter_ext_interval`: two tests that agree on an interval keep the same part of it. This also needs no hypothesis on `vs`.
- **Well-formedness is used once, at the end.** `filter (contains vs) (interval 0 65536) ≡ vs` when `vs` is `WellFormed 65536`, by `ext`: both sides are ascending and contain the same values.
- **It computes.** `triple_runs_normalize` builds a 6,144-value bitset by `refl` inside a build that takes under 2 s.

## What is proven, and what is only stated

Proven, all in `specs/Lemmas/Normalize.antt` and checked by `bazel build //...`:

- The four lemmas that the brief asks for:
  - `normalize_values : (bm : Bitmap) → BitmapOk bm → bitmap_values (normalize bm) ≡ bitmap_values bm`
  - `normalize_ok : (bm : Bitmap) → BitmapOk bm → BitmapOk (normalize bm)`
  - `normalize_id : (bm : Bitmap) → WriterForm bm → normalize bm ≡ bm`
  - `normalize_writer : (bm : Bitmap) → WriterForm (normalize bm)`
- The bitset part:
  - `to_bitset_values : (vs : List ℕ) → WellFormed 65536 vs → words_values 0 (to_bitset vs) ≡ vs`
  - `pack_words_length`, `pack_words_all` (every word `< 2 ^ 64`), `pack_word_below`, `pack_word_values`, `pack_words_values`, `word_step`
- Per container:
  - `normalize_container_values`, `normalize_container_ok`, `normalize_container_id`, `normalize_container_writer`
  - `normalize_keys`, `normalize_containers_values`, `normalize_containers_ok`
- General tools:
  - `interval_append`, `contains_interval`, `filter_append`, `filter_ext_interval`, `filter_interval_wf`
- **`exact_gives_valid : EncodeIsExact → EncodeIsValid`.** This was not in the brief. It takes five lines from the lemmas above, and it shows that the restated statements fit together: `EncodeIsExact` applied to `normalize bm` gives `EncodeIsValid`, because `encode (normalize bm) ≡ encode bm`. It does not prove either statement.

Stated only, as `abbrev pub … : Type 0` in `specs/Format.antt`, for milestone 5:

- `EncodeIsValid = (bm : Bitmap) → BitmapOk bm → (v : valid (encode bm)) × (bitmap_values (decoded (encode bm) v) ≡ bitmap_values bm)`, with no size hypothesis.
- `EncodeIsExact = (bm : Bitmap) → BitmapOk bm → WriterForm bm → decode (encode bm) ≡ Some bm`
- `DecodeIsWellFormed`, unchanged.

Why no size hypothesis is needed any more. The same argument is in the comment above the statements:

- `encode` writes `normalize bm`, in which every container takes at most 8,192 bytes:
  - an array container: 4,096 × 2 = 8,192 bytes at most
  - a bitset container: exactly 1,024 × 8 = 8,192 bytes
  - a run container: 2 + 4 × 2,047 = 8,190 bytes at most
- `BitmapOk` allows at most 65,536 containers.
- The headers take at most 4 + 8,192 + 4 × 65,536 + 4 × 65,536 = 532,484 bytes.
- So the last container starts at most at 532,484 + 65,535 × 8,192 = 537,395,204, which is below 2³² = 4,294,967,296.

## Examples

**New**, all in `specs/Lemmas/Examples.antt` and checked by `refl`:

- **`bitset_fixture`**: the brief's 8,208 bytes, built from literals and `copies`. I checked the bytes against the format spec before using them:
  - `3a 30 00 00` is the cookie 12346; `01 00 00 00` is one container
  - `07 00` is key 7, and `00 10` is cardinality − 1 = 4,096, so the container holds 4,097 values, which makes it a bitset
  - `10 00 00 00` is the offset 16, which is right since the headers take 4 + 4 + 4 + 4 bytes
  - 512 bytes `ff` are words 0 to 63; `01` is the low byte of word 64; 7,679 bytes `00` are the other 7 bytes of word 64 plus 959 × 8 bytes
  
  Both `bitset_fixture_decodes : decode bitset_fixture ≡ Some bitset_bitmap` and `bitset_fixture_encodes : encode bitset_bitmap ≡ bitset_fixture` hold.
- **`runs_with_offsets`**: 59 bytes with SERIAL_COOKIE and four containers (two run containers, two array containers), so the offset header is there. Each byte is explained in a comment. The run flags are `09` and the offsets are 37, 43, 45 and 49. Its examples `_decodes`, `_encodes` and `_set` hold.
- **Normalization:**
  - `many_runs_normalize`: the 2,048 runs (0,0), …, (4094,0), built by the helper `spaced_runs`, normalize to `array (spaced 0 2048)`.
  - `many_runs_encodes`: they encode as cookie 12346, one container, key 0 with cardinality − 1 = 2,047 (`ff 07`), offset 16, then the 2,048 even values. Those bytes come from a separate helper `spaced_bytes`, not from `encode`'s own `le_bytes`.
  - `many_runs_decodes`: the result decodes to the array.
  - Also added: `triple_runs_normalize`, where 2,048 runs of 3 values become a bitset of 128 words `0x7777777777777777` and 896 zero words, and `limit_runs_kept`, where 2,047 runs stay a run container.
- **`not_a_byte`**: replaced, as the brief says, by `[58,48,0,0, 1,0,0,0, 0,0,0,0, 16,0,0,0, 256,0]`, which is refused. Its counterpart `a_byte`, ending in `0,1`, decodes to `[(0, array [256])]`. Since 256 + 256 × 0 = 0 + 256 × 1, only the byte check tells the two apart.

**Changed:** none of the existing examples' expected bytes changed. Every existing example has at most two containers and no run container of more than 2,047 runs, so `normalize` leaves it alone and `encode` gives the same bytes as before. The only example that was removed is the old `not_a_byte`, which the brief asked me to replace.

## Touching runs

`runs_ok_b` and `RunsOk` are unchanged. The `READING:` comment on `run_container` now records that the reference libraries all reject touching runs when they validate a buffer:

- CRoaring: "run start equal to last end, should have combined" (`src/containers/run.c`, `878e4bf8`)
- roaring-rs: rejects a start at or before the previous end plus one (`roaring/src/bitmap/serialization.rs`, `59b85667`)
- Java: `RunContainer.validate` does the same (`f0995715`)

I took these citations from the brief and did not open those repositories.

## Correction to the task 02 report

`docs/reports/02-spec.md` says: "My decoder and encoder are exact inverses on well-formed bitmaps." **That was false.** Two things were wrong with it:

- **The counterexample.** Take 32,767 containers (keys 0 to 32,766), each with the 32,768 runs (0,0), (2,0), …, (65534,0). Every container is `RunsOk` and the bitmap is `BitmapOk`.
  - The headers take 4 + 4,096 + 8 × 32,767 = 266,236 bytes, and each container takes 2 + 4 × 32,768 = 131,074.
  - So the last container starts at 266,236 + 32,766 × 131,074 = 2³² + 69,624.
  - The old `encode` wrote that offset through `le_bytes 4`, which silently dropped the high bits, so the offset came out as 69,624. `decode` then refused the buffer, since the offset is not where the container starts.
  - So `decode (encode bm) ≡ Some bm` failed for this well-formed `bm`. The old `EncodeIsValid` survived only by its hypothesis `length (encode bm) ≤ 2 ^ 32`.
- **The size hypothesis was also stricter than needed.** Only the containers' start positions are stored in 32 bits, not the buffer's length.

What holds now:

- `encode` writes `normalize bm`, so for every `BitmapOk bm` it writes a valid buffer that decodes to the same set (`EncodeIsValid`, stated).
- It is an exact inverse only on bitmaps in `WriterForm` (`EncodeIsExact`, stated). A bitmap with a run container of more than 2,047 runs decodes to another bitmap holding the same set.

The task 02 report also said that a 2,047-run limit could not go in `RunsOk` without breaking `DecodeIsWellFormed`. That is still true, and it is why the limit lives in `WriterForm` and `normalize` rather than in the invariant. I have left `docs/reports/02-spec.md` as it was, as the record of that run.

## Open goals and blockers

- **Open by design:** `EncodeIsValid`, `EncodeIsExact` and `DecodeIsWellFormed` are not proved. That is milestone 5's work. By `exact_gives_valid`, it is enough to prove `EncodeIsExact` and `DecodeIsWellFormed`.
- **Blockers:** none for the task. Two commands were refused because nothing could approve them:
  - A `cd … && sed` to read part of the AnTT skill. I used the Read tool instead.
  - A `python3 -c` to convert a hex number. I used `printf` instead.
  
  Neither cost anything.

## Time and proof runs

- **Wall clock:** 03:40 to about 03:53 UTC by `date`, about 13 minutes.
- **Proof runs:** about 22 `bazel build` runs (including `measure.sh`) and one `bazel run //:roarproof.dev`.
- **Typical run:**
  - A warm `bazel build //:roarproof` after an edit to a spec file took 0.7 to 1.9 s.
  - `infra/scripts/measure.sh cold //...` took 16.0 s wall clock, with a 10.95 s critical path; the baseline warm build before any edit took 29 s.
  - The peak memory that `measure.sh` prints (about 11.5 MB) is the Bazel client's, and says nothing about the checker.
- **Proof attempts:** the lemma file needed two attempts. The only error was a wrong `ap` in `interval_append`.

## What the next run should do first

1. For milestone 5, prove `EncodeIsExact` and `DecodeIsWellFormed`. Then `exact_gives_valid` gives `EncodeIsValid` for free.
2. For `EncodeIsExact`, the arithmetic in the comment above the statements in `specs/Format.antt` is what keeps every offset below 2³²:
   - Each container takes at most 8,192 bytes when the bitmap is in `WriterForm`.
   - There are at most 65,536 containers, which is `length_between` on the ascending 16-bit keys.
   - The cardinality − 1 of each container fits in 16 bits.
3. The `Ascending` / `ascending_b` bridge that the task 02 report mentions is still needed by both theorems.
4. For milestone 3, the code's conversion of a run container past 2,047 runs should match `normalize_runs`. Then encoding the in-memory bitmap needs no normalization at all, by `normalize_id`.
