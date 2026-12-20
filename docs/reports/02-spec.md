<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 02, the specification

**Status: done.** Every part of the brief is in place. The only open items are the two milestone-5 theorems, which the brief says to state and not prove. There are no holes, `axioms`, `unproved` or `proved = False`.

## How to check it

```
bazel build //:roarproof     # the crate and its spec: exits 0
bazel build //...            # the crate and experiments/hello: exits 0
```

The crate is the repository root package (`BUILD.bazel`, a `rattle_library` named `roarproof` on `@rattle//library/std`). `src/lib.rt` is a stub (`#![targets("x86_64-linux")]` only), so milestone 3 adds code to the same crate. Specs are imported as `Rattle.roarproof.specs.<File>`, and lemmas as `Rattle.roarproof.specs.Lemmas.<File>`. `specs/Lib.antt` re-exports Model, Containers and Format, so a clause can write `specs.add`, `specs.BitmapOk`, `specs.decode` and so on.

To make sure the build really checks the spec, I added a false lemma (`0 ≡ 1` by `refl`) to `specs/Lemmas/Model.antt`. Both `.dev` and `bazel build` refused it with `expected type ◌≡◌ {A = ℕ} 0 1`. I then removed it.

## Files

| File | Contents |
|---|---|
| `specs/Model.antt` | The set model: `All`, `Ascending`, `WellFormed bound`, `Set32`; `contains`, `add`, `filter`, `remove`, `and`, `andnot`, `or`, `xor`, `xorb`, `cardinality`, `iterate` |
| `specs/Containers.antt` | `key_of`, `low_of`, `combine`; `Container` (`array`, `bitset`, `run`), `values`, `ArrayOk`, `BitsetOk`, `RunsOk`, `ContainerOk`; `Bitmap`, `keys`, `BitmapOk`, `bitmap_values`, `bitmap_contains`, `bitmap_cardinality` |
| `specs/Format.antt` | Readers `u8`/`u16`/`u32`/`u64`, `header`, `descriptive`, `offset_header`, the three container readers, `parse`, `decode`, `valid`, `decoded`; `encode`; the statements `EncodeIsValid` and `DecodeIsWellFormed` |
| `specs/Lemmas/Model.antt` | Lemmas about the model |
| `specs/Lemmas/Containers.antt` | Lemmas about the split, containers and bitmaps, and the counterexample |
| `specs/Lemmas/Examples.antt` | Buffers checked by `refl` |

## The model, and why

A set is a **sorted list of distinct `ℕ`, each below a bound**: `WellFormed bound s = Ascending s × All (λ y. y < bound) s`, and `Set32 = WellFormed (2 ^ 32)`. I kept the brief's suggestion, for its reasons: equality of sets is equality of lists (proved, see `ext`), cardinality is `length`, and iteration is the list. Making the bound a parameter lets the same model and the same lemmas serve container values (bound `2 ^ 16`) and bitmap values (bound `2 ^ 32`).

Choices inside the model:

- **`Ascending` relates every pair**: each member is below every later one (`All (λ y. x < y) rest × Ascending rest`). It is not just a chain of neighbours. This makes `filter` and joining lists easy to prove, and needs no transitivity. The format's Bool check `ascending_b` is the neighbour chain, since it computes in linear time. Milestone 5 has to connect the two, which is a short induction.
- **Invariants are `Type 0` predicates and operations compute.** So the format examples check by `refl`.
- **The operations need no well-formedness to be defined.** `remove`, `and` and `andnot` are one `filter`. `or s t` adds the members of `s` into `t` one at a time, and `xor s t = or (andnot s t) (andnot t s)`. This avoids a two-list merge, which AnTT would reject as not structural without fuel. It is quadratic, but this is a spec, and it makes every meaning proof a short induction.
- **What I dropped:** a Bool `well_formed` checker as the invariant. It computes, but every proof would need Bool splitting, and the `Type 0` form came out much simpler. I also dropped a neighbour-chain `Ascending`, which needs transitivity in every filter proof.

## What is proven

All of this is checked by `bazel build //:roarproof`.

**Model** (`specs/Lemmas/Model.antt`):

- Meaning, as Bool equations that hold for any list:
  - `contains_add : contains (add x s) y ≡ (eqb y x || contains s y)`
  - `contains_remove`, `contains_and`, `contains_andnot`, `contains_or`
  - `contains_xor : … ≡ xorb (contains s y) (contains t y)`
  - `contains_filter`, `contains_append`
- The same meanings as propositions: `add_iff`, `remove_iff`, `and_iff`, `andnot_iff`, `or_iff`, `xor_iff`. For example, `contains (add x s) y ≡ true ↔ (y ≡ x) ⊎ (contains s y ≡ true)`.
- Each operation keeps a set well formed, for any bound:
  - `wf_add` needs `x < bound`
  - `wf_remove`, `wf_and`, `wf_andnot`, `wf_or`, `wf_xor`, `wf_filter`
  - the `Ascending` and `All` parts are also stated on their own: `ascending_add`, `all_add`, …
- `ext`: two ascending lists with the same `contains` are equal.
- Cardinality:
  - `cardinality_add`: `cardinality (add x s) ≡ cond (contains s x) (cardinality s) (suc (cardinality s))`
  - `cardinality_remove`, the same for `remove`
  - `cardinality_below`: a well-formed set has at most `bound` members
  - `length_between`
- Tools for later proofs: `by_cond`, `all_mono`, `all_append`, `all_contains`, `all_of_contains`, `all_always`, `not_contains_below`, `ascending_append`, `filter_all`, and Bool helpers.

**Containers** (`specs/Lemmas/Containers.antt`):

- The split: `combine_split`, `key_of_combine`, `low_of_combine`, `low_of_below`, `key_of_below`.
- Each well-formed container's abstraction is a well-formed 16-bit set: `container_wf`, from `runs_wf` and `bitset_wf`, which rest on `interval_*`, `runs_*`, `word_*` and `words_*`.
- **`bitmap_wf : BitmapOk bm → Set32 (bitmap_values bm)`**.
- **`representations_differ`**: `[(0, array [0, 1])]` and `[(0, run [(0, 1)])]` are both `BitmapOk`, have the same `bitmap_values`, and are not equal.
- Membership and cardinality by container:
  - `bitmap_contains_values : ContainersOk bm → contains (bitmap_values bm) x ≡ bitmap_contains bm x`
  - `bitmap_cardinality_values`
  - `contains_shift`, `eqb_combine`

**Format examples** (`specs/Lemmas/Examples.antt`, all by `refl`):

- `with_runs` is a 21-byte SERIAL_COOKIE buffer, written by hand, holding a run container and an array container. It decodes to `[(0, run [(10, 2)]), (1, array [5])]`, it is `valid`, its set is `[10, 11, 12, 65541]`, and `encode` gives back the same bytes.
- `without_runs` is a 30-byte SERIAL_COOKIE_NO_RUNCONTAINER buffer with an offset header, written by hand. It decodes to `[(0, array [3, 7]), (2, array [65535])]`, it is `valid`, its set is `[3, 7, 196607]`, and `encode` gives back the same bytes.
- The spec's own worked example (25 bytes) decodes and encodes as expected. The empty bitmap does too.
- Nine buffers are refused: bad cookie, a trailing byte, truncated, wrong offset, unsorted array, unsorted keys, wrong run cardinality, adjacent runs, and an entry ≥ 256. (The commit message for the format said eleven; it is nine.) `separate_runs` shows that the same runs with a gap are accepted.
- A bitset container of 4,097 values (8,192 bytes, built with a helper) satisfies `decode (encode bm) ≡ Some bm`, and its set is `interval 458752 4097`.

## Open: the two milestone-5 theorems, stated and not proved

Both are in `specs/Format.antt` as `abbrev pub … : Type 0`:

- `EncodeIsValid = (bm : Bitmap) → BitmapOk bm → length (encode bm) ≤ 2 ^ 32 → (v : valid (encode bm)) × (bitmap_values (decoded (encode bm) v) ≡ bitmap_values bm)`
- `DecodeIsWellFormed = (bytes : List ℕ) (v : valid bytes) → BitmapOk (decoded bytes v)`

**The size hypothesis in `EncodeIsValid` is needed: without it the statement is false.** Offsets are 32-bit. A well-formed bitmap can have 65,536 run containers of up to 32,768 runs each (131,074 bytes), so containers can start past `2 ^ 32`. Such a bitmap has no valid encoding with an offset header. This only happens with run containers of more than 2,047 runs, which the spec asks writers not to produce. Another option is to limit runs to 2,047 in `RunsOk`. That would break `DecodeIsWellFormed`, because "readers must still accept run containers with more than 2047 runs". So I chose the hypothesis.

My decoder and encoder are exact inverses on well-formed bitmaps. So milestone 5 could prove the stronger `decode (encode bm) ≡ Some bm` and get `EncodeIsValid` from it. That is probably the easier route.

## Ambiguities in the format spec, and how I read them

Each one is also marked `READING:` in `specs/Format.antt`.

1. **The cookie 12346.** The spec says the first 32 bits must *equal* SERIAL_COOKIE_NO_RUNCONTAINER, but also that only the low 16 bits are tested. I require all 32 bits to equal 12346. A word with low half 12346 and a non-zero high half is refused.
2. **The number of containers with 12346** is a 32-bit field. I require it to be at most 65,536. I allow 0, for the empty bitmap, which the spec says should use this cookie, although elsewhere it says there are "between 1 and 65536" containers.
3. **The padding bits** of the last run-flag byte, past `size`, are ignored.
4. **Offsets must be exactly where each container starts**, counted from the cookie. The spec only says that they are stored. Checking them is what lets a validated buffer be read at random without more checks. So a buffer with an offset header and a container starting at or past `2 ^ 32` is invalid.
5. **Keys must be strictly increasing.** The 32-bit section never says so, but a bitmap has one container per key, and the 64-bit section orders buckets by key.
6. **"Sorted" array values** means strictly increasing.
7. **The cardinality in the descriptive header** must equal the bitset's popcount, and the sum of `length + 1` over a run container's runs.
8. **Runs:**
   - A run may not go past 65,535.
   - "Non-overlapping and sorted" is read as *non-adjacent* too: the next run starts at least two past the end of the one before. This matches the in-memory invariant in the brief, and it makes `DecodeIsWellFormed` true without the decoder having to merge runs.
   - The number of runs has no limit, since "readers must still accept" more than 2,047.
9. **Trailing bytes** make a buffer invalid for `decode`/`valid`. `parse` returns the bytes left over, for a 64-bit stream later.
10. **Bytes are `List ℕ`.** Any entry ≥ 256 makes a buffer invalid.
11. **Encoder choice:** SERIAL_COOKIE_NO_RUNCONTAINER when there is no run container, as "Isomorphism to its binary representation" suggests. Otherwise SERIAL_COOKIE, with an offset header only from NO_OFFSET_THRESHOLD = 4 containers.

I read the spec from `https://raw.githubusercontent.com/RoaringBitmap/RoaringFormatSpec/master/README.md`, fetched on 2026-12-20. I didn't commit a copy.

## Time and runs

- Wall clock: 01:51 to about 02:10 UTC by `date`, about 20 minutes. That seems short for the work done, but it is what the clock printed.
- Proof runs: about 20 `bazel run //:roarproof.dev` runs and about 10 `bazel build` runs.
- A typical `.dev` run took a few seconds once the Bazel server was warm. The first one took 40 s, while Bazel loaded and analysed.
- `infra/scripts/measure.sh cold //:roarproof`: 16.1 s wall clock, and Bazel reported a 11.1 s critical path. Most of that is the taken library proofs.
- `measure.sh warm //:roarproof` after a comment edit to a lemma file: 1.1 s.
- The 11.5 MB peak memory that `measure.sh` printed is the Bazel client only, so it says nothing about the checker.

## Blockers met

- A `python3` heredoc that I used to edit a file was refused ("contains multiple operations"). I used the Edit tool instead.
- Reading a file under `/tmp` was refused, because it is outside the working directories. I downloaded the spec into the repository instead, and deleted it afterwards.

Neither blocked the task.

## Notes for other milestones

These are outside this task, so I didn't do them:

- `BitmapOk` does not require at most 65,536 containers, because it follows from ascending 16-bit keys. Milestone 5 needs that fact (a `length_between` on `keys`) for the cookie's count field.
- `RunsOk` allows up to 32,768 runs. If milestone 3 wants the 2,047-run limit for writers, it belongs in the code's conversions, not in the invariant. See above.

## What milestone 3 should do first

1. Read `specs/Containers.antt` and the lemma names above. Container contracts should say `values result ≡ Model.add low (values c)` and so on, and cite `contains_*`, `wf_*`, `container_wf` and `ext`. With `ext`, two well-formed results that agree on `contains` are equal lists. That is how a container's `values` gets matched to a model operation without computing it.
2. Write the array container first. Its abstraction is the identity, and `ArrayOk` is `WellFormed 65536 × length ≤ 4096`. Then write run containers, citing `runs_wf`, and bitsets, citing `bitset_wf` and the `word_*`/`words_*` lemmas.
3. Put `by_cond` and `all_mono` in the default tactic's rule set early. Most of the goals here came down to splitting a `cond` and weakening an `All`.
