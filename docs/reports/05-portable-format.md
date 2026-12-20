<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 05, the portable format

All four parts are done, the optional Part D included, and every goal is
closed. Nothing is assumed: there is no `unproved`, `proved = False`, `axioms`
or `--unproved` anywhere in the repository, and no file is left out of the
build. The published verdict (`--define checked=off`) is at the end.

## How to check it

```
bazel build //...
```

This exits 0. It checks the crate (`//:roarproof`, specs, code and proofs) and
the interop binary (`//experiments/interop`, whose own code is proved too: it
has a tactic, `experiments/interop/proofs/Lib.antt`, and no goals open). On
this box a warm `infra/scripts/measure.sh warm //...` takes 10–16 s wall clock
(the last one 9.98 s) and about 1.3 GB.

**What is kept out of the build:** nothing. `BUILD.bazel` builds every file
under `src/`, `specs/` and `proofs/`; `experiments/interop` is a target of
`//...`. `experiments/format-testdata/` holds data only.

## What is proven

### Part A: the three theorems (`specs/Lemmas/`)

- `encode_is_exact : EncodeIsExact` (`specs/Lemmas/Encode.antt`): for
  `BitmapOk`, `WriterForm` bitmaps, `decode (encode bm) ≡ Some bm`.
- `encode_is_valid : EncodeIsValid` (`specs/Lemmas/Encode.antt`), by
  `exact_gives_valid`.
- `decode_is_well_formed : DecodeIsWellFormed` (`specs/Lemmas/Decode.antt`):
  every container reader yields a `ContainerOk`, non-empty container, and
  `parse` checks the keys.
- The steps the task lists, each as a lemma: readers against writers (`u16`,
  `u32`, `u64`, `many` over `all_le_bytes`, `pair16` over `runs_bytes`, and the
  run flags; `specs/Lemmas/Readers.antt`), tests against predicates
  (`ascending_b ≡ true` iff `Ascending`, `runs_ok_b ≡ true` iff `RunsOk`), each
  written container reads back with its start position, every container takes at
  most 8,192 bytes, and so every offset fits in 32 bits.

### Part B: the code

On `RoaringBitmap` (`src/bitmap.rt`):

| function | contract (all proved) |
|---|---|
| `serialized_size(&self) -> usize` | `result ≡ length (specs.encode self.now)` |
| `serialize(&self) -> Vec<u8>` | `result ≡ specs.encode self.now` |
| `deserialize(bytes: &[u8]) -> Option<RoaringBitmap>` | `result ≡ specs.then (specs.decode bytes.now) (λ d. Some (specs.normalize d))` |
| `validate(bytes: &[u8]) -> bool` | `result ≡ is_some_b (specs.decode bytes.now)` |

`deserialize`'s single equation says both things the task asks: it is `None`
exactly when `decode` is `None`, and `Some (normalize d)` exactly when `decode`
is `Some d`. `is_some_b` (`specs/Lemmas/InPlace.antt`) is `false` on `None` and
`true` on `Some _`, so `validate` is `true` exactly when `decode` succeeds.

**One function per spec reader.** For `deserialize` (`src/serial.rt`,
`src/container.rt`, answers in `proofs/Reading.antt`):

- `read_u8`, `read_u16`, `read_u32`, `read_u64`, `read_pair16` against `u8` …
  `pair16`, and `read_u8s` … `read_pairs` against `many n R`, all stated as
  `at bytes.now result ≡ R (drop p bytes.now)`: the reader at position `p`
  returns what the spec reader returns on the bytes that are left.
- `read_header ≡ specs.header` (through `at_header`, which says how the code
  holds the run flags), `read_pairs` is the descriptive header (`descriptive`
  is `many count pair16`), `read_offsets ≡ offset_header`.
- `Container::read_array`, `read_bitset`, `read_run` and `Container::read`
  against `array_container`, `bitset_container`, `run_container` and
  `container`, normalized.
- `read_containers ≡ specs.containers` (normalized entries, their keys, their
  positions), `same_positions ≡ same_list`, `expand_bits ≡ all_bits`,
  `flag_at`, `offsets_ok`.

For `validate`, which allocates nothing (`src/inplace.rt`, answers in
`proofs/InPlace.antt`): it reads every value where it is, because every value
the format repeats has a fixed width. `many n R` from `p` reads the values at
`p`, `p + w`, `p + 2w`, … when they fit and fails when they don't
(`many_fixed`, `many_short`). In order:

- `u16_at`, `u32_at`, `u64_at` (the value at `q`);
- `check_header ≡ specs.header` (with `run_header_at` for the run cookie) and
  `flag_in` (container `i`'s run flag, read from its byte);
- `offsets_end ≡ offset_header`;
- `ascending_at2` and `ascending_at4 ≡ ascending_b` of the values in place,
  `count_at` (a bitset's cardinality in place), `runs_ok_at` (`runs_ok_b`
  and the run cardinality);
- `skip_array`, `skip_bitset`, `skip_run`, `skip_container`: where
  `array_container` … `container` ends, or `None`;
- `walk_in`: `specs.containers` in place, with each offset compared with its
  container's position as the walk goes (`offset_matches`);
- `validate`, which joins them.

`serialize` and `serialized_size` were committed in 08c235a.

### Part C: the official test files

`experiments/format-testdata/` holds `bitmapwithoutruns.bin`,
`bitmapwithruns.bin`, `README.md` and the spec's `LICENSE` (Apache-2.0), all
from RoaringFormatSpec at commit e7b5d62c.
`experiments/interop` is a `rattle_binary` that reads standard input and checks:

- that `validate` accepts the file and rejects it one byte short and one byte
  long;
- that `View::contains` (Part D) agrees with the expected bitmap;
- that `deserialize` accepts it;
- that its values are exactly those of the bitmap built with `insert` from the
  README's rule;
- that `serialize` gives back the file byte for byte.

```
$ bazel run //experiments/interop < experiments/format-testdata/bitmapwithoutruns.bin
read 72616 bytes
cookie: SERIAL_COOKIE_NO_RUNCONTAINER, 11 containers, offset header: true
  key 0: 66 values, array container
  key 1: 34 values, array container
  key 4: 9227 values, bitset container
  key 5: 21845 values, bitset container
  key 6: 21846 values, bitset container
  key 7: 21845 values, bitset container
  key 8: 21845 values, bitset container
  key 9: 3392 values, array container
  key 10: 20896 values, bitset container
  key 11: 65536 values, bitset container
  key 12: 13568 values, bitset container
validate: true
validate, without the last byte: false; with a byte more: false
view: contains agrees with the expected bitmap on every value in [0, 900000)
small bitmap (23 bytes, no offset header): view contains agrees on every value in [0, 140000)
deserialize: accepted, 200100 values
expected bitmap: 200100 values
values: the same
serialize: 72616 bytes, serialized_size says 72616
round trip: byte for byte the same
OK

$ bazel run //experiments/interop < experiments/format-testdata/bitmapwithruns.bin
read 48056 bytes
cookie: SERIAL_COOKIE, 11 containers, offset header: true
  key 0: 66 values, array container
  key 1: 34 values, array container
  key 4: 9227 values, bitset container
  key 5: 21845 values, bitset container
  key 6: 21846 values, bitset container
  key 7: 21845 values, bitset container
  key 8: 21845 values, bitset container
  key 9: 3392 values, array container
  key 10: 20896 values, run container
  key 11: 65536 values, run container
  key 12: 13568 values, run container
validate: true
validate, without the last byte: false; with a byte more: false
view: contains agrees with the expected bitmap on every value in [0, 900000)
small bitmap (23 bytes, no offset header): view contains agrees on every value in [0, 140000)
deserialize: accepted, 200100 values
expected bitmap: 200100 values
values: the same
serialize: 48056 bytes, serialized_size says 48056
round trip: byte for byte the same
OK
```

(Bazel's own progress lines go to stderr and are left out.)

**What each file should hold, worked out before trusting it.**

- Key 0, [0, 65,536): the multiples of 1,000, so 66 values (0 … 65,000), an
  array.
- Key 1: the multiples of 1,000 from 66,000 to 99,000, so 34 values, an array.
- Keys 4 to 9 hold the multiples of 3 in [300,000, 600,000).
  - Key 4, from 300,000 to 327,679: 9,227 values.
  - Keys 5 to 8: 21,845 or 21,846 values each, by where the first multiple of
    3 falls.
  - Key 9, from 589,824 to 599,999: 3,392 values, an array, since that is at
    most 4,096.
  - Keys 4 to 8 are bitsets.
- Keys 10 to 12 hold all of [700,000, 800,000):
  - key 10, from 700,000: 20,896 values;
  - key 11: all 65,536;
  - key 12, up to 799,999: 13,568 values.
  - Each is one run in the run file and a bitset in the other.
- The total is 200,100 values in 11 containers.

The sizes check by hand:

- Without runs: 8 (cookie and count) + 44 (descriptive) + 44 (offsets) = 96
  header bytes, then arrays 2·(66 + 34 + 3,392) = 6,984 bytes, then 8 bitsets
  of 8,192 bytes = 65,536. That is 72,616.
- With runs: 4 (cookie) + 2 (flag bytes) + 44 + 44 = 94 header bytes, then the
  same 6,984 of arrays, then 5 bitsets (40,960 bytes) and 3 runs of 2 + 4 bytes
  each (18). That is 48,056.

Both files round-trip byte for byte, so our encoder and Java's agree on them.

## Part D: a validated buffer, read in place

`src/view.rt`, with answers in `proofs/View.antt` and lemmas in
`specs/Lemmas/View.antt`:

```
pub struct View<'a> {
    bytes: &'a [u8], count, has_runs, flags_at, has_offsets, p1, p2, p3,
    ghost ok: { ViewOk bytes.now count has_runs flags_at has_offsets p1 p2 p3 },
}
impl<'a> Model for View<'a> { Value = specs.Bitmap; View = λ bytes …. or_empty (specs.decode bytes.now) }

View::new(bytes: &'a [u8]) -> Option<View<'a>>   ensures { result ≡ specs.decode bytes.now }
View::contains(&self, x: u32) -> bool            ensures { result ≡ specs.bitmap_contains self.now x }
```

**The invariant.** `ViewOk` says that `decode` succeeds on the bytes: there
are entries `cs` with `decode bytes ≡ Some (entries cs)`, and the walk over
the containers from `p3` gives exactly `cs` and ends at the end of the buffer.
It also gives the bounds that reading in place needs. When there is an offset
header, it says that the offsets at `p2` are `same_list` with the containers'
positions.

**How a view is made.** `View::new` is the only way to make one. It runs the
same checks as `validate` and builds the view only when they succeed. The
ghost field is proved from them (`validate_ok`).

**What `self.now` is.** As a bitmap, a view is `or_empty (decode bytes)`.
Under the invariant that is the decoded bitmap `d`, so `View::new`'s
`result ≡ specs.decode bytes.now` says that `Some v` means `v.now ≡ d`.

**`contains`, with an offset header** (`jump_has`):
1. `find_key` scans the descriptive header in place for the key.
2. `u32_at` reads that container's offset.
3. `container_has` reads the container at that offset in place:
   - `arr_has` scans an array;
   - `bits_has` tests one bit of one word;
   - `runs_has` scans the runs.

The proof uses three facts:
- `walk_at`: in a walk that succeeds, entry `i`'s container is what `container`
  reads at `positions cs [i]`.
- `same_list_get`: offset `i` is that position.
- `member_at` and `member_absent` from task 04, on the `BitmapOk` that
  `decode_is_well_formed` gives: keys are unique, so only entry `i` can hold
  `x`.

**Without an offset header** (`walk_contains`: the run cookie and fewer than
four containers), it walks the containers with `skip_container`. It looks
inside the one whose key matches, and keeps `found ≡ bitmap_contains (entries
cs_so_far) x` as its invariant.

**Nothing is allocated.** Every read is `u16_at`, `u32_at` or `u64_at` on the
borrowed slice.

**Interop checks.** The binary also checks `View::contains` against the
expected bitmap's `contains`:
- on every value in [0, 900,000) of both test files. Both have offset headers,
  so this exercises the jump.
- on every value in [0, 140,000) of a small run-cookie bitmap with two
  containers (23 bytes, no offset header), built and serialized by the
  binary. This exercises the walk.

All three agree:

```
view: contains agrees with the expected bitmap on every value in [0, 900000)
small bitmap (23 bytes, no offset header): view contains agrees on every value in [0, 140000)
```

**Not done.** `find_key` is a linear scan of the descriptive header, not a
binary search. A binary search would need the keys' ascending order in the
invariant (it is in `BitmapOk`), and it is left for later.

## Which proofs were hard, and what they cost

Most goals took one to three dev runs (`bazel run //:roarproof.dev -- --only
PREFIX`, 1–12 s each). The tactic (`grind`) closed many `returns` goals and
dispatchers by itself. I checked once that this was real: a deliberately wrong
`deserialize` contract was reported as an open goal. The costly ones:

- **The container walk** (`read_containers` for `deserialize`, `walk_in` for
  `validate`).
  - Each needs a Σ-typed loop invariant: some `cs` with
    `containers total (take i ds) flags (drop p bytes) ≡ Some (cs, drop pos
    bytes)`, plus the keys, positions and (for `validate`) the running offset
    check.
  - Each step goes through a lemma (`containers_step` / `walk_in_step`) that
    peels one container off `specs.containers`.
  - `read_containers` took about 10 runs; `walk_in` took 4.
- **`deserialize` and `validate` themselves.** These are long case trees, one
  branch per way to fail.
  - I moved each failure into a spec lemma (`decode_none1` … `decode_none4`,
    `dec_bad`, `dec_more`, `dec_ok`, and `val_none1` … `val_none4`,
    `validate_at`). Each code goal then became a chain of rewrites into one
    lemma.
  - About 8 runs for `deserialize`, 3 for `validate`.
- **Reading in place.** Proving that `many n R (drop p bytes)` is the list of
  values at `p`, `p + w`, … (`many_fixed`, `many_short`) needed:
  - a `Bytes` hypothesis, since `u8` rejects bytes ≥ 256;
  - care with `w * suc k` (`mul_suc`).

  About 6 runs. After that, every in-place reader was short.
- **Part D: the view's invariant (`ViewOk`).** `View::new` must build an
  8-part ghost record from `validate`'s facts (`validate_ok`, `offs_ok`). Each
  time the invariant grew (for example, adding the offsets for the jump), `new`
  needed a new component. About 10 runs over the view proofs.
- **Part D: jumping to container `i`.** `walk_at` proves that the bytes at the
  `i`-th stored offset parse as the `i`-th container. It goes through
  `walk_at_step`, `same_list_get` and the `Rest` lemmas (`arr_rest`,
  `bs_rest`, `run_rest`), which say where each kind of container ends. Then
  `jump_found` / `jump_absent` connect it to `bitmap_contains`. This took
  about 8 runs, mostly on matching the shape of the `i`/offset pattern.
- **Part D: membership inside a container.** `arr_has`, `runs_has` and
  `bits_has` each needed a loop invariant tying the scan to `has_in`, with
  `contains_step`, `run_step_has` and `bc_snoc`. Each took about 3 runs.
- **Run flags.** `flag_in` reads bit `i % 8` of byte `i / 8` by halving.
  Relating that to `first_flag (drop i (take count (all_bits flags)))` needed
  `bits_get`, `all_bits_get` and `flag_bit`; about 5 runs.

No single run was long: the longest was the first cold build of the session,
about 43 s. A warm `//...` verdict took 10–16 s.

## Anything awkward in `specs/Format.antt` (described, not changed)

- `run_header` bounds the container count only through the cookie (`size =
  cookie / 65536 + 1`, so at most 65,536). That is right, but nothing names the
  bound, and the code has to rederive it for its own `count ≤ 65536` facts.
- `offset_header false _ bytes = Some ([], bytes)`. The no-offsets case
  therefore yields an empty list rather than "no list", and every proof that
  joins the two cases does a case analysis. `parse` then guards the comparison
  with `not h.offsets || same_list o.0 …`, so the empty list is never
  compared, but a reader has to see that. I used `off_cond` to equate
  `not has || same_list (cond has os []) ps` with `not has || same_list os ps`.
- `parse` checks the keys and the offsets in one `cond` (`ascending_b (keys …)
  && (not h.offsets || …)`). Code that checks them separately has to rejoin
  them as one boolean before any spec lemma applies.
- A container's position is stored as `total - length rest` (the bytes left),
  not as an index. That is natural for a reader of `List ℕ`, but every proof
  turns it back into a position with `length-drop`.
- `u8` rejects bytes ≥ 256, so every lemma that reads in place needs a
  `Bytes bs` hypothesis. The code gets it from the slice's item ranges.
- `then` and `many` nest deeply. Several `ap`/`then_eq` steps need their
  implicit arguments given, or the elaborator picks the wrong `B`.

## Open goals and blockers

None. Every goal in Parts A to D is closed, with no `unproved`, `axioms` or
`proved = False`. The only part of Part D left undone is a binary-search
`find_key`; see Part D.

## Time and proof runs

- Started at 07:04 UTC. Part A was done by 07:29, `serialize` by 07:42,
  `deserialize` by 08:27, Part C by 08:30, and `validate` by 08:57. Part D
  (walking) was done by 09:15, and the offset jump by 09:23.
- About 150 proof runs, counting both `.dev` iterations and `bazel build`
  checks. A typical `.dev` run took 1–12 s; a warm `//...` build took
  10–16 s.

## What the next run (milestone 6) should do first

- Start from `specs/Lemmas/InPlace.antt`. Its lemmas (`vals_at`,
  `many_fixed`, `walk_in_step`, `walk_view`) are what any further in-place
  reader needs, such as a 64-bit extension. `specs/Lemmas/View.antt` adds
  membership in place (`has_in`, `walk_at`, `jump_found`).
- If lookups in the view matter, make `find_key` a binary search. Its
  invariant would need the keys' ascending order, which `ViewOk` could carry
  from `decode` (`BitmapOk`).
- Two of the lemma files are long: `specs/Lemmas/Reading.antt` (855 lines) and
  `InPlace.antt` (about 650). Their sections are independent, so they could be
  split by topic before they grow.
- The tactic proves dispatchers and simple `returns` goals well. It is worth
  trying `grind` before writing an answer by hand.

## The published verdict

Run once, after the last code commit (f683e21), from a clean tree:

```
bazel build --define checked=off //...
```

- Exit status: **0** ("Build completed successfully, 31 total actions").
- Elapsed time: 283.5 s (critical path 282.7 s). It started at 09:23:18 UTC
  and finished at 09:28:05 UTC.
- It was slow because `checked=off` is a new configuration: it re-checked
  `@rattle//library/core` cold, and that took most of the time. It had 59
  action cache hits.

This commit changes only this report.
