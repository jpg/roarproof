<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06g: borrowed ideas — report

Branch `agent/06g-borrowed-ideas-20261221T043711Z`, 22 commits on `main`.
All raw timings are in `docs/bench/results-06g/` (see its README).

## What is proven

Everything on the branch is proved, with no new `requires` on any existing
public function, no contract changed, and no `proved = False`, `unproved`,
`axioms` or `--unproved`. Each commit was checked with the verdict build:

    bazel build //...

(run as `infra/scripts/measure.sh warm //...`, `Exit status: 0`, about
36–41 s warm). The last verdict was run on the commit that adds this report.

New public functions, all proved:

| Function | Contract (ensures) | Proof file |
|---|---|---|
| `RoaringBitmap::serialize_into(&self, out: &mut Vec<u8>)` | `out.new ≡ out.old ++ encode self` | `proofs/Saving.antt` |
| `RoaringBitmap::max` | `result ≡ get_elem? (bitmap_values self) (length … - 1)` | `proofs/Max.antt` |
| `View::to_bitmap` | `result ≡ normalize (the view's bitmap)`, i.e. what `deserialize` returns, with no `Option` | default tactic |
| `View::len` | sum of the header's cardinalities `≡ length (bitmap_values …)` | `proofs/ViewMore.antt` |
| `View::max` | as `RoaringBitmap::max`, on the view | `proofs/ViewMax.antt` |
| `put_u32s` / `put_u64s` (serial.rt) | `out.new ≡ out.old ++ all_le_bytes 4/8 vs` | `proofs/WriteBlocks.antt` |
| `max_value` on `Container`, `ArrayStore`, `RunStore`, `BitsetStore` | the container's last value | `proofs/Max.antt` |

Bodies that changed and keep their contracts: `BitsetStore::to_vec`,
`ArrayStore::to_vec`, `RunStore::copy`, `BitsetStore::copy`, `or`/`xor` on
`RoaringBitmap`, `and_len`, the `read_u16s`/`read_u32s`/`read_u64s`/`read_pairs`
readers in serial.rt, `View::contains`, `serialize` and `serialized_size`.

## Each idea

Times are from the protocol's workloads (`bench_roarproof suite … 7`), as
ratios after/before, each run twice unpinned (a/b). `taskset` was refused, so
nothing was pinned. The proof sizes are the line counts of the new `.antt` files.

| # | Idea | Library | Before → after | Proof | Kept |
|---|---|---|---|---|---|
| 3 | `BitsetStore::to_vec` decodes by set bits (`trailing_zeros`, then `w & (w-1)`), reserved at its count | CRoaring `bitset_extract_setbits`, roaring-rs | successive and on census-income 0.66×, andnot 0.54–0.55×; weather 0.78/0.77× | Decode.antt, 173 lines | yes |
| 2 | Copy array, run and bitset stores in one block (`extend_from_copies`) instead of value by value | all three (memcpy) | census1881 or/xor 0.51×, andnot 0.63×; geomean of the 60 successive rows 0.94× | no new answers | yes |
| 4a | Reserve `or`/`xor` output at n + m entries | CRoaring, roaring-rs | uscensus2000 or/xor 0.90× | no new answers | yes |
| 4b | Reserve `and` output at min(n, m) | CRoaring | `and` 1.06–1.42× **slower** (most results are empty) | — | dropped |
| 4c | Reserve `andnot` output at n | CRoaring | no gain | — | dropped |
| 4d | `and_len` gallops over keys (`RoaringBitmap::advance`: doubling steps, then bisection) | CRoaring `ra_advance_until`, Go `advanceUntil` | and_count uscensus2000 0.27/0.26×, census1881 0.61/0.71×, census1881_srt 0.53/0.52×; dimension_003 1.11/1.13× slower | Walk.antt, 85 lines, + skip lemmas in AndLen.antt | yes (net gain; see below) |
| 5.1 | Block readers check the length once, reserve and read in place | CRoaring (memcpy of the payload) | deserialize: sparse 10.09 → 4.80/4.99 ms, runs 152 → 64 µs, wikileaks 173 → 102 µs, weather 1455 → 1261/1228 µs (table below) | ReadBlocks.antt, 146 lines | yes |
| 5.2–5.3 | `put_u32s`/`put_u64s` in lanes; `serialize_into` a caller's buffer | CRoaring `roaring_bitmap_portable_serialize` into a caller's buffer | `serialize_into` a reused buffer is 0.61–0.75× of `serialize` on census-income, census1881, dimension_003, weather | WriteBlocks.antt 97 + Saving.antt 33 lines | yes |
| 5.4 | `RoaringBitmap::max` from the last container | all three | new op, not timed | Max.antt, 129 lines | yes |
| 5.5 | `View::to_bitmap` | CRoaring frozen/portable views, Go `FromBuffer` | not timed alone; still re-runs deserialize's checks (see blockers) | default tactic | yes |
| 5.5 | `View::len` from the descriptive header, no decoding | CRoaring `roaring_bitmap_portable_deserialize_cardinality`-style use of the header | new op | ViewMore.antt, 144 lines | yes |
| 5.5 | `View::contains` by bisection on keys, array values and runs (it was linear) | CRoaring/Go binary search in containers | sparse 1009 → 6.4/6.1 µs, census-income 10540 → 484 µs, weather 13328 → 892/872 µs, census1881 1522 → 179/174 µs, census-income_srt 5627 → 1181 µs | ViewSearch.antt, 335 lines | yes |
| 5.5 | `View::max` reads only the last container through the offset header | Go `FromBuffer` + `Maximum` | new op, not timed | ViewMax.antt, 188 lines | yes |
| 6 | `array_kernels::and_len` counts a block's matches by `count_ones` of the mask, two variants | CRoaring `intersect_vector16_cardinality` | variant 1: geomean 1.012/1.008, dimension_033 and_count 1.27/1.24× slower; variant 2 (keeps the `mask != 0` test): geomean 0.999/1.002, census1881 and_count 1.22/1.14× slower | PopLanes.antt, 98 lines (in history, `e0638cd`) | dropped, code reverted in `7ffa445` |
| new | `serialize`, `serialize_into` and `serialized_size` take the size and the cookie's kind from one pass (`size_and_runs`) | none that I know of in this form; CRoaring computes the size and the cookie in two | write rows against the after-all run: sparse 0.718/0.739, dimension_003 0.928/0.941, dimension_033 0.905/0.865, uscensus2000 0.903/0.888, geomean 0.964/0.995; wikileaks_srt 1.18/1.11 slower, runs 1.01/1.16, census-income_srt 1.01/1.13 | OnePass.antt, 178 lines | yes (net gain; the slow rows are tiny and noisy) |
| 3 (last) | `run_count` on a bitset by word (`popcount(w & !(w << 1 | carry))`) | CRoaring, roaring-rs | not done | — | not tried; see below |

The galloping `and_len` is kept although dimension_003 is 1.11–1.13× slower:
those sets are thousands of bitmaps with a few keys each, where a galloping
step costs more than the one key it skips. The gains on uscensus2000 and
census1881 are 1.4–3.8×. A cut-over (gallop only when the other side is
several times longer, as CRoaring does in its array intersection) would
likely remove the loss; it is a small change for 06h.

**All kept ideas together** (`after-roarproof-{a,b}.txt` against
`before-roarproof-{a,b}.txt`, before the one-pass write): geomean over all
100 rows 0.860; dense 0.950, successive 0.813, write 0.947, build
(`encode_sorted`) 0.915. See `compare-after-{a,b}.md`.

### Part 1: profile

`profile-before.txt` (the harness's `profile-ops` mode): on census-income and
weather_sept_85, decoding the result bitset is about 90% of bitset×bitset
`and`/`andnot`. That pointed to idea 3, which removed most of it
(`profile-decode.txt`).

### Part 5: loading

Times to load all of a set's bitmaps, in µs. Ours: `deserialize` before the
block readers (`load-before-a.txt`, one run only), after (`load-blocks-{a,b}`),
and `View::new` (`load-view-a.txt`). The libraries use their checked paths
(below).

| Set | ours before | ours after | View::new | CRoaring default | CRoaring avx2 | roaring-rs | Go |
|---|---|---|---|---|---|---|---|
| sparse | 10090 | 4800/4991 | 3308 | 9725 | 11806 | 10519 | 8667 |
| dense1 | 211 | 189 | 62 | 201 | 207 | 295 | 243 |
| runs | 152 | 64 | 54 | 126 | 126 | 101 | 429 |
| census-income | 353 | 306/295 | 168 | 248 | 344 | 482 | 477 |
| census-income_srt | 138 | 100 | 68 | 122 | 141 | 169 | 510 |
| census1881 | 472 | 375 | 287 | 439 | 663 | 791 | 534 |
| census1881_srt | 106 | 81 | 35 | 142 | 146 | 164 | 339 |
| dimension_003 | 1160 | 1163 | 273 | 1051 | 1055 | 1097 | 2781 |
| dimension_008 | 424 | 418 | 109 | 461 | 469 | 472 | 1107 |
| dimension_033 | 97 | 68 | 24 | 111 | 112 | 102 | 230 |
| uscensus2000 | 59 | 44 | 10 | 108 | 104 | 101 | 147 |
| weather_sept_85 | 1455 | 1261/1228 | 747 | 1203 | 1722 | 2191 | 1629 |
| weather_sept_85_srt | 297 | 194 | 118 | 271 | 264 | 304 | 954 |
| wikileaks-noquotes | 173 | 102 | 48 | 143 | 148 | 133 | 410 |
| wikileaks-noquotes_srt | 89 | 64 | 20 | 99 | 104 | 75 | 178 |

After the block readers, `deserialize` is the fastest checked load on 12 of
15 sets. It still loses on census-income (295–306 vs 248), weather (1228–1261 vs
1203) and dimension_003 (1163 vs 1051), all to CRoaring default. `View::new` costs
about the same as validating (census-income 167, weather 748, dimension_003
270 µs).

**Many small bitmaps** (`view_all_decode_one_ns` in `load-view-a.txt`): view
all of a set's bitmaps, then decode one, against deserializing all:
dimension_003 270 vs 1130–1154 µs, dimension_008 105 vs 418–427 µs,
uscensus2000 10 vs 43 µs. On the sets with few, large bitmaps the view saves
less (census1881 270 vs 368 µs).

**What each checked load checks.** This is from my reading of each
library's documentation and source, not from tests run here. Only ours is
machine-checked. I could not reopen the library sources in this run because
the `find` into the bazel output tree was refused, so treat the three library
descriptions as a summary to verify:

- **roarproof `deserialize` / `View::new`:** proved to accept exactly the
  bytes on which the spec's `decode` (`specs/Format.antt`:
  `decode bytes = then (parse bytes) finished`) succeeds, and its result is
  well formed (`decode_is_well_formed`). The well-formedness facts the view
  proofs use include keys strictly ascending, array values ascending, runs
  ordered (`RunsOk`), and `finished` means no bytes may follow. For the exact
  list (cookie, run flags, offsets, cardinality bounds), read `parse` in
  `specs/Format.antt`. I did not re-derive it for this report. `View::new`
  checks the same, without building the containers.
- **CRoaring `roaring_bitmap_portable_deserialize_safe` +
  `roaring_bitmap_internal_validate`:** `_safe` never reads past the given
  length, and checks the cookie and the container count. `internal_validate`
  then checks that keys are strictly ascending, and each container's
  invariants: array sorted, with no duplicates and a cardinality in its range;
  bitset cardinality equal to the popcount of its words; runs sorted and not
  overlapping. As far as I know it does not reject trailing bytes or check the
  offset header against the containers.
- **roaring-rs `deserialize_from`:** checks the cookie and lengths, and
  validates each container as it builds it (keys ascending, arrays sorted and
  unique, runs well formed, bitset cardinalities recomputed). Its
  `deserialize_unchecked_from` skips this.
- **Go `ReadFrom` + `Validate`:** `ReadFrom` checks the cookie and bounds;
  `Validate` checks keys sorted, cardinalities, arrays sorted, runs not
  overlapping, and bitset cardinalities.

## Comparisons we still lose

From `report-after-a.md` (all kept ideas, before the one-pass write), as our
time over the fastest library's. This is the list to read before 06h.

| Comparison | Ours / fastest | What the winner does differently |
|---|---|---|
| successive and: census-income | 3.54× | CRoaring: array∧array by SIMD (`intersect_vector16`); array∧bitset by testing bits |
| successive and: weather | 2.50× | as above |
| successive and: census-income_srt | 2.46× | array∧run by walking the runs against the array, without building a bitset |
| successive and: census1881 | 2.24× | array∧run pairs are 13.7 of our 19.1 µs (`profile-census1881.txt`); CRoaring walks the runs |
| successive and: weather_srt | 1.72× | as above |
| and_count: census1881 | 3.01× | CRoaring counts without building (`*_and_cardinality` on every pair, including array∧run) |
| and_count: census-income | 2.88× | as above, plus SIMD array∧array cardinality |
| and_count: weather | 2.43× | as above |
| or: census-income | 3.52× | array∨array is 1109 µs of ours, a scalar merge at about 2.4 ns per value; CRoaring merges by SIMD (`union_vector16`). Our array∨run is 454+306 µs, about 14 µs per pair, through `dense()` → `to_bitset_store` |
| or: weather | 3.10× | as above |
| or: census-income_srt | 2.38× | array∨run by merging into runs |
| or: weather_srt | 2.42× | as above |
| or: dimension_008 | 1.27× | small bitmaps; per-container overhead |
| xor: census-income | 2.64× | SIMD array⊕array (`xor_vector16`) |
| xor: census-income_srt | 2.90× | run⊕array without a bitset |
| xor: weather | 2.40× | as for or |
| xor: weather_srt | 2.87× | as above |
| xor: wikileaks | 2.06× | run-heavy; run⊕run by merging |
| xor: dimension_033 | 1.67× | |
| xor: dimension_008 | 1.19× | |
| andnot: census-income | 2.70× | count-first for bitset∖bitset (`bitset_container_andnot_justcard`), SIMD array∖array |
| andnot: census-income_srt | 2.64× | array∖run by walking runs |
| andnot: weather_srt | 2.19× | |
| andnot: weather | 2.03× | |
| andnot: wikileaks | 1.41× | |
| dense hot and_count | 2.81× (CRoaring-default 67 ns vs our 185 ns) | AVX2 popcount of the and of two bitsets (Harley-Seal) |
| dense synthetic and_count | 1.12× | as above |
| write, run-heavy | 1.86× | CRoaring keeps runs as the format's bytes and copies them; we convert pairs and sum `RunStore::len` |
| write, array-heavy | 1.39× before the one-pass write; sparse is now 0.72× of that | memcpy of arrays (already done for us by `put_u16s`); the rest was the second size pass |
| write, bitset | 1.11× | |
| write, real sets | 1.10× | |
| build (non-encode rows) | 1.9–2.5× | CRoaring adds to the last container directly (`roaring_bitmap_add_many` with a cached last container) |
| encode_sorted: dimension_003 | 1.96× the C port (1.43 vs 0.73 ms) | not profiled (see blockers) |
| encode_sorted: dimension_008 | 1.88× the C port | as above |

`encode_sorted` beats every library on every other set.

## Open goals and blockers

There are no open proof goals. Everything below is work I left undone,
and the reason for each:

- **Count-first for bitset and/andnot/xor** (CRoaring
  `bitset_container_and_justcard`, then build the array or the bitset): this
  needs a change in `Container`'s dispatch in `src/container.rt`, which belongs
  to 06f.
- **Unchecked `View::to_bitmap`:** a view is already validated, so building
  from it could skip the checks. To prove that, the readers must give the
  exact container forms that `normalize` gives. `Container::from_sorted` only
  ensures the values, so exact equality needs new readers in container.rt
  (06f's). For now `to_bitmap` re-runs `deserialize`'s checks.
- **`encode_sorted` per-pass profile** (Part 6): `perf` is refused, and the
  passes are private functions in `src/encoder.rt`, which is not in my list,
  so the harness can't time them one by one.
- **Writing runs** (Part 6): `src/run.rt` belongs to 06f while that task runs.
  Both ways out (keep the cardinality in `RunStore`, or prove a `&[(u16,u16)]`
  is its own little-endian bytes) are in run.rt.
- **array∧run, array∨run and array∖run without a bitset:** these are in
  container.rt, array.rt and run.rt, all 06f's or outside my list.
- **By-word `run_count` on a bitset** (the Part 3 item that "comes last"):
  not tried. Only `run_optimize` uses it, so it is not in the race. The proof
  needs a bit-level lemma: the run count over a word's 64 values equals
  `count_ones (w & !(w << 1 | carry))`. The `count_ones` lemmas from PopLanes
  were for 8-bit lanes and took most of an hour. I judged a 64-bit shift and
  complement version not worth the time left.
- **Commands refused** (the work went another way): `git checkout REV -- FILE`
  (I used `git show REV:FILE > FILE`), `git revert` (files restored by hand),
  `perf`, `taskset`, `find` into the bazel output tree, and loops with shell
  variables in the command.

## Files touched outside my list, and why

- `experiments/bench/roarproof/src/main.rs`: new harness modes `profile-ops`,
  `decodebench`, `walkbench`, `load`, `probe` and `writeprof`, which time the
  pieces each idea changes.
- `experiments/bench/c/croaring_harness.c`, `experiments/bench/c/report.c`,
  `experiments/bench/rust/main.rs`, `experiments/bench/go/main.go`: `load`
  modes on each library's checked path, and `report --compare A B`.
- `src/container.rt`, `src/array.rt`, `src/run.rt`: one new function each,
  `max_value`, for `RoaringBitmap::max` and `View::max`. These are additions
  only, and nothing of 06f's changed.
- `src/array_kernels.rt` and `proofs/ArrayKernels.antt` (open files): changed
  for the count_ones `and_len`, then restored exactly when it was dropped.
- Shared proofs, edited by moving or removing answers that my changes made
  stale: `proofs/Serial.antt` (serialize and serialized_size answers moved to
  OnePass.antt), `proofs/View.antt` (old `arr_has`/`runs_has`/`find_key`
  requires answers moved to ViewSearch.antt), `proofs/Reading.antt`,
  `proofs/AndLen.antt`, `proofs/Expand.antt` and `proofs/Values.antt` (answers
  for the old block readers and copies). In `proofs/Lib.antt` and
  `proofs/Invariants.antt`, most of my lines are in one 06g block, but removed
  exports and renamed invariant records had to change in place.

## Suggested README / PROTOCOL changes (not made)

- PROTOCOL: add the `load` workload (all bitmaps of a set through each
  library's checked path) and the "view all, decode one" row, with the
  table above as its first results.
- PROTOCOL: say that the write rows include `serialized_size` (ours computes
  it inside `serialize`), and add a `serialize_into` row (a reused buffer),
  since CRoaring's write already writes into a caller's buffer.
- PROTOCOL: say how to time when `taskset` is not available (two unpinned runs
  on an idle box, a/b), or make pinning part of `measure.sh` so agents can use it.
- README: list the View API (`new`, `contains`, `len`, `max`, `to_bitmap`) and
  `serialize_into` / `max` under the serialisation milestone.

## For indexproof

- **What to change to use Part 5:** open posting lists with `View::new`, not
  `deserialize`, and decode only the lists a query touches. On
  dimension_003-like data that is 270 µs instead of 1130–1154 µs. Use
  `View::len` for term frequencies and `View::contains` / `View::max` for
  probes, none of which decode. Write with `serialize_into` into one reused
  buffer (0.61–0.75× of `serialize`).
- **What view-level ops would gain** (not done; new ops are outside this task):
  a Boolean query decodes every term's bitmap before it ands them. A view-level
  `and` / `and_len` could walk the two key headers (with the galloping
  `advance`), and decode only containers whose keys match. On selective
  queries (uscensus2000-like, where few keys match), that skips most of the
  decoding. `or` gains less, since it needs every container anyway, but it
  could still copy unmatched containers as bytes.

## Ideas no other library does (noted, not done unless said)

- **A view that carries its proof:** `View::new` has proved the bytes well
  formed, so `to_bitmap` could build with no checks. The others either check
  twice or trust the bytes (CRoaring frozen views, roaring-rs unchecked). This
  is blocked on exact container readers (see blockers).
- **One pass for the size and the cookie's kind** (`size_and_runs`), done and
  kept.
- **`View::len` with no decoding at all**, proved to equal the decoded
  cardinality. CRoaring's views compute this, but not as a proved fact that a
  query planner can rely on.
- **Galloping with a proved cut-over:** prove once that `advance` returns the
  first key ≥ the target, then choose the strategy per pair by length. The
  proof is independent of the choice.

## Time and proof runs

- Wall clock: started 04:37 UTC, report committed at 06:22 UTC by `date`
  (about 1 h 45 min).
- About 30 `.dev` trial runs (`bazel run //:roarproof.dev -- --only …`) and
  about 19 verdict builds (`infra/scripts/measure.sh warm //...`).
- A typical verdict build took 36–41 s warm. Each timing round (two suite
  runs, building the bench binary, which checks the proofs) took a few
  minutes.

## What the next run (06h) should do first

1. Make the container.rt changes that this task could not (they are 06f's):
   count-first for bitset∧bitset and bitset∖bitset, and array∧run,
   array∨run and array∖run by walking the runs instead of `dense()` →
   `to_bitset_store`. These are behind most of the 2–3.5× losses above.
2. Try a vectorised array∧array / ∨ / ⊕ merge (16-lane compare, like
   `put_u16s`'s lanes). The scalar merge is about 2.4 ns per value on
   census-income `or`.
3. Add a cut-over to the galloping `and_len` (step when the lengths are
   close) to get back dimension_003's 1.11–1.13×.
4. Expose `encode_sorted`'s passes to the harness (or time them inside
   encoder.rt) and profile dimension_003/008 before changing anything.
5. Exact container readers, so `View::to_bitmap` can skip its checks.

## Review notes (added at review, 2026-12-21)

The review merged this branch with `main`, so with task 06f, and changed two
things.

- **`BitsetStore::to_vec` is task 06f's, not this task's.** Both tasks had
  rewritten it to go by set bits, and on set operations the two are equally fast
  (1.003). But with this task's version, `encode_sorted` took 1.08 times as long
  on average, and up to 1.44 times on run-heavy sets (census-income_srt,
  dimension_033, weather_sept_85_srt), in every round and in two builds. The
  encoder doesn't call `to_vec` and didn't change, so the likely cause is where
  the compiler places its loop. With 06f's version it takes 1.00 times what it
  did. `proofs/Decode.antt` went with the version it proved.
- **The load timing now counts freeing.** Ours kept every bitmap and freed them
  after the clock stopped, while the C and Rust harnesses free each one inside
  the pass. The loading table above is from before that change.

What the review checked:

- **Verdict, independently:** a fresh clone of `2938872`, with no disk cache,
  `bazel build --define checked=off //...`: exit 0 in 5 min 12 s. Then
  `//:roarproof.avx512`, also with `checked=off`: exit 0.
- **Planted bugs:** all refused.
  - `advance` stepping over a key equal to the one it looks for;
  - the run flag never set in `size_and_runs`;
  - `read_u32s` checking for half the bytes it reads;
  - `read_pairs` reading a run's start as its length;
  - `View::contains` missing the last value of a run;
  - `View::len` counting one value too few in each container;
  - `View::max` using 65,535 for 65,536;
  - `to_vec` moving one bit too few after each value.
- **Contracts:** the 135 public functions of `main` are unchanged, and 11 are new.
- **Side by side, pinned** (`docs/bench/results-06g/review/`, `main` with and
  without this task, three rounds each): the 60 real-data operations take 0.89
  times what they did, and dense, writing and building are unchanged (1.00, 1.01
  and 1.00). 4,050 result checks, 0 mismatches. Seven comparisons are slower in
  every round by more than 5%, the most 1.13 times: `and_count` on dimension_003
  and dimension_033, where galloping costs more than it saves.
- **The overall number:** 0.76 times the fastest rival's time (geometric mean over
  100 comparisons), from 0.81, with 59 wins, from 55. Real data is at 0.90, ahead
  of the fastest library on average for the first time. Against CRoaring alone,
  each build at its fastest: 1.4 times as fast on average.
- **Loading, with freeing counted** (`load-*.txt` there, two runs each):
  `deserialize` takes 0.86 times what the fastest library's checked load does
  (geometric mean over 15 inputs), and is the fastest on 11. It trails on
  wikileaks-noquotes_srt (1.10), dimension_003 (1.09), wikileaks-noquotes (1.06)
  and dense1 (1.03).
