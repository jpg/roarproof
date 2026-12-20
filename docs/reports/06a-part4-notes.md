<!-- SPDX-License-Identifier: Apache-2.0 -->

# 06a, parts 3b and 4: `and_len` and the faster bodies (notes)

These are running notes for task 06a, part 3b (`RoaringBitmap::and_len`) and
part 4 (replacing slow placeholder bodies). Every public contract is unchanged:
`git diff main -- src` shows no changed `ensures`, `requires`, `ghost` or
`#[total]` line on an existing function or type. Only bodies and doc comments
changed, and private or `pub(crate)` helpers were added. Nothing uses
`unproved`, `proved = False`, `axioms` or `--unproved`.

The verdict for everything below is `bazel build //...`, which exits 0. Before
14:20 UTC I checked with `bazel build //:roarproof //experiments/interop:interop`.
`bazel run //experiments/interop:interop < experiments/format-testdata/bitmapwithruns.bin`
prints `OK`: it reads, checks, round-trips and lists the values of the spec's
test bitmap, which goes through the new `to_vec` paths for all three kinds of
container.

## Part 3b: `RoaringBitmap::and_len`

- **New:** `pub fn and_len(&self, other: &RoaringBitmap) -> u64`, with
  `ensures { result ≡ length (specs.and (specs.bitmap_values self.now) (specs.bitmap_values other.now)) }`.
  It allocates nothing.
- **How:** a two-pointer walk over the keys. Each pair of equal keys goes to
  `Container::and_len`, which dispatches on the two kinds:
  - bitset × bitset: `BitsetStore::and_len` sums `count_ones` of the ANDed
    words;
  - an array on either side: `ArrayStore::count_in` counts the array's values
    that the other container holds;
  - otherwise: `RunStore::count_in` walks the values of the runs and asks the
    other container. With two run containers this is O(values × log runs), now
    that `RunStore::search` is a binary search. A real run-against-run counting
    merge would be faster; that is left for later.
- **Not `#[total]`:** marking it would mean measures for every helper loop.
- **Proofs:** `proofs/AndLen.antt` (535 lines) plus the invariants in
  `proofs/Invariants.antt`.

## Part 4: the bodies that were replaced

| Function | Was | Is now |
| --- | --- | --- |
| `Container::optimize` | always built a run store (via `to_runs`: 65,536 `contains` and a `RunStore::insert` per value, which is linear in the runs), then picked the smallest kind | counts the runs without building anything (`run_count`). An array or a bitset is returned as it is unless runs are smaller; a run store is built only when runs win |
| `ArrayStore::run_count`, `BitsetStore::run_count`, `Container::run_count` | (new, private) | one backward pass over the array; for a bitset, one pass over the 65,536 positions using the O(1) `contains`, with no allocation |
| `ArrayStore::to_runs` | `RunStore::insert` per value (a search each time) | `RunStore::push_last` per value (new: appends at the end, no search) |
| `BitsetStore::to_array`, `BitsetStore::to_runs` | 65,536 `contains`, with `insert` into the output | `ArrayStore::from_sorted(self.to_vec())`, then `ArrayStore::to_runs` for runs |
| `BitsetStore::to_vec` | (new) | word by word; each word is halved until no set bit is left, so an empty word costs one test |
| `RunStore::to_vec` | (new) | expands each run |
| `RunStore::to_array`, `RunStore::to_bitset` | 65,536 `contains`, each a linear scan of the runs, with `insert` | `from_sorted(self.to_vec())` |
| `Container::to_vec` | `scan` (65,536 `contains`) for bitsets and runs | the store's own `to_vec`; the private `scan` was removed |
| `RoaringBitmap::search` | linear scan of the keys | binary search |
| `ArrayStore::search` | linear scan | binary search |
| `RunStore::search` | linear scan of the runs | binary search. This also speeds up `RunStore::contains`, `insert` and `remove` |
| `Container::copy` | always `from_sorted(to_vec())`, so runs became an array or a bitset | a bitset or a run store is copied as it is (new `BitsetStore::copy`, `RunStore::copy`); an array is still rebuilt from its values |
| `ArrayStore::push_last`, `RunStore::push_last` | (new) | add a value above all the others |

Not changed:

- `RunStore::len` already sums over the runs, which is O(runs), not O(values).
  I left it alone.
- `BitsetStore::run_count` still steps through 65,536 positions, but each step
  is an O(1) bit test. A per-word transition count (`w ^ (w << 1)` and a carry)
  would be faster; that is left for later.

Where the answers live:

- `proofs/Speed.antt` (362 lines): `push_last`, `run_count`, `optimize`.
- `proofs/Search.antt` (308 lines): the three binary searches. The shared
  lemmas `lo_step`, `hi_step`, `asc_le`, `after_of`, `starts_le`,
  `start_mono` and `ends_upto` are pub.
- `proofs/Expand.antt` (259 lines): `RunStore::to_vec`,
  `BitsetStore::to_vec` (lemmas `wv_in`, `wv_out`, `wv_zero`, `bit_in`,
  `bit_out`) and both `copy` functions.
- Loop invariants: `proofs/Invariants.antt`.

The old answers for the replaced linear searches and the 65,536-step scans were
deleted from `proofs/Bitmap.antt`, `Array.antt`, `Run.antt`, `Convert.antt` and
`Values.antt`.

## Commits

- `4822d5e`: all of part 3b and part 4 above, as one commit, checked by
  `bazel build //...` exiting 0.
  - It is one commit because `bazel build //...` was not allowed before
    14:20 UTC. By the time that restriction was lifted, all the replacements
    were already proved together in one working tree, and they share files
    (`Invariants.antt`, `Lib.antt`, `container.rt`).
  - Splitting them afterwards without interactive staging would have meant
    rebuilding intermediate trees by hand.
  - Each replacement keeps its own section of proof (the files above), so any
    one of them can be reverted on its own if needed.
- The next commit adds only this notes update.

## Proof cost

- Proof runs: about 36 in total. That counts `bazel run //:roarproof.dev -- --only ...`
  runs and `bazel build //:roarproof` runs, plus two builds with a bug injected
  on purpose to confirm that the build really checks: `if next` for
  `if !next` in `run_count`, and `lo = mid` for `lo = mid + 1` in
  `RunStore::search`. Both builds failed as expected, and the bugs were
  reverted.
- Typical times: a `.dev` run takes 5–10 s, and `bazel build //:roarproof`
  takes about 10 s, both incremental.
- New proof: about 1,460 lines in the four new files, plus about 60 lines of
  invariants. About 300 lines of old answers were deleted.
- Most answers worked on the first or second try. The fixes were field names
  (`known.mid.is`, not `.ensures`), a missing `inl` import, and the shape of an
  if/else chain whose middle arm returns (`way.if-key-k.is` directly, with no
  nested `branch`).

## Open goals and blockers

None. Every goal of the new and changed functions is proved.

## Time

- Started 12:58 UTC, finished 13:41 UTC: about 45 minutes of wall-clock time.
- About 36 proof runs (see above).

## Round 2

Asked for by the coordinator after the round 1 measurements. Same rules: no
contract on an existing pub item changed (`git diff main -- src` shows only
moved `to_array` functions and the deleted private `scan`), everything proved,
`bazel build //...` exit 0 before every commit.

### What was replaced, by commit

| Commit | What it was | What it is now |
|---|---|---|
| `f30420a` | `Container::and/or/xor/andnot` with a bitset on one side listed and merged the values | the other side becomes a bitset (`to_bitset_store`) and the op goes word by word; array `andnot` anything filters the array (`keep_out`) |
| `2a7b19c` | `serialize` grew its output by pushes | reserves `serialized_size()` once (`reserve_exact`) |
| `fa20920` | `RoaringBitmap::search`, `ArrayStore::search`: binary search every time | check the last entry first, so values in order (`from_slice`, in-order `insert`) skip the search |
| `55c5bd3` | `and_len` on run × run went value by value | when cheap (`runs_cheap`), run by run: `rank` at each run's two ends (`RunStore::and_len_runs`) |
| `4988a38` | `RunStore::to_bitset` inserted value by value | whole words a run covers are set at once (new `BitsetStore::fill_word`), the rest by `insert` |
| `98798fd` | `and_len` on run × bitset (either order) went value by value through `Container::contains` | `RunStore::count_in_bits`: words a run covers count by `count_ones` (new `BitsetStore::word_count`), the rest by `contains` |
| `4c6cfa1` | `and/or/xor/andnot` of two non-bitsets (run × run, run × array, array × array) always listed and merged | if either side holds over 2,048 values (`Container::dense`), go through two bitsets word by word |
| `87ae0a4` | `BitsetStore::run_count` tried all 65,536 values | an empty word is skipped in one step |

Bitset × runs for or/xor/andnot now gets the word fill for free, because
`to_bitset_store` on a run container is `RunStore::to_bitset`.

### Proof cost

- Proof runs this round: about 43 (`.dev` runs plus `bazel build //...` runs).
- Typical times: a `.dev` run takes 5–10 s and `bazel build //...` 10–15 s,
  both incremental.
- New proof: `proofs/RunCount.antt` (308 lines: `rank`, `and_len_runs` and
  their list lemmas), `proofs/Fill.antt` (440 lines: `fill_word`,
  `RunStore::to_bitset`, `word_count`, `count_in_bits`). There were also
  additions to `Search.antt` (+93), `FastPaths.antt` (+62), `AndLen.antt`
  (+65), `Speed.antt` (+100, `run_count` rewritten around the new branch) and
  `Invariants.antt` (+45). That is about 1,100 new proof lines in total.
- `Container::dense` and the four bitset paths behind it needed no new
  answer: the default tactic proved them.
- Things that cost a retry:
  - a `requires` with two clauses is answered by `record { unnamed-1 = …;
    unnamed-2 = … }`, not by a tuple;
  - changing which function a `match` arm calls renames its facts
    (`count_in-in-Bitset` became `count_in_bits-in-Bitset`), so the
    `Container::and_len` answers had to follow;
  - to see the facts of a goal that already has an answer, remove the answer
    and its `Lib.antt` export for one `.dev` run.

### Not done, and why

- `BitsetStore::from_sorted` still calls `insert` per value. `insert` is
  already O(1), so setting bits directly would save only the membership test.
- Run × run `and` does not intersect runs directly. A large pair now goes
  through two bitsets (`dense`), which is about 3 × 1,024 word operations; a
  small pair still merges at most 4,096 values.
- `BitsetStore::run_count` is not truly per word. A count by `count_ones` of
  `w & !(w >> 1 | carry)` would need lemmas tying `count_ones` of such
  expressions to `run_count`, which there was no time for. Only empty words
  are skipped; full words are not.
- `serialize` still pushes byte by byte (`put_u64`). `Vec::extend_from_slice`
  exists upstream, but its contract is in terms of `Clone` and it pushes
  element by element too, so it would gain nothing.

### Open goals

None.

### Time

- Round 2 ran from about 13:45 to 14:26 UTC (about 40 minutes of wall-clock
  time), with about 43 proof runs.
- Both rounds together: about 85 minutes and about 79 proof runs.

## Round 3

Asked for after the round 2 measurements showed the array paths dominating.
Same rules as before: no contract on an existing pub item changed, everything
proved, and `bazel build //...` exits 0 before every commit.

### What was replaced, by commit

| Commit | What it was | What it is now |
|---|---|---|
| `9db0205` | `and_len` on two arrays: a binary search in the other array for each value (`ArrayStore::count_in`) | one two-pointer counting walk over both slices, with no allocation (new `merge::and_len`, wrapped by `ArrayStore::and_len`); when one side is more than 64× smaller, the search over the small side is kept |
| `fa9c1e3` | array × array `and/or/xor/andnot` copied both arrays (`to_vec`) and then merged the copies (and `and` sent big pairs through two bitsets) | merge straight from the two stores' slices (`ArrayStore::and_vec/andnot_vec/or_vec/xor_vec`), then `Container::from_sorted`, which moves the `Vec` into an array store without copying (or builds a bitset over 4,096 values) |
| `22b8c6f` | the four merges grew their output from `Vec::new()` | one `reserve_exact` up front: the smaller length for `and`, the first length for `andnot`, the sum for `or`/`xor` |

So an array × array result now costs one allocation (the merge output),
instead of the two input copies plus the output and its regrowth.

### Proof cost

- Proof runs: about 17 (`.dev` runs plus three `bazel build //...` runs).
- Typical times: a `.dev` run takes 5–10 s and `bazel build //...` about 10 s.
- New proof: about 60 lines in `proofs/Merge.antt` (the `merge::and_len`
  walk: overflow, step, return), 6 lines of invariant, and about 50 changed
  lines in `proofs/AndLen.antt`. The `Container::and_len` answers follow the new
  array × array branch, and adding `ArrayStore::and_len` renamed some facts
  (`and_len` became `and_len-in-Bitset`, `in-Array-store` became
  `in-Array-store-2`/`-3`).
- The four `*_vec` wrappers, the new container arms and the `reserve_exact`
  calls needed no new answer: the default tactic proved them.
- One trick was needed: calling `a.len()` inside an `if` before the loop
  renamed the loop's own `len` facts. Binding `let n = a.len()` first kept the
  old names.

### Not done, and why

- `serialize` with fewer checked pushes: nothing cheaper is available to
  prove against.
  - Rattle's `Vec::resize` is specified through `Clone` relations, and it
    fills element by element anyway.
  - Writing by index after a resize would mean re-proving every byte writer
    against `set` on lists, instead of the current `out.old ++ bytes` form.
  - `extend_from_slice` has the same `Clone`-based contract.
- `from_slice` / `from_sorted` building each container straight from the
  sorted values of one key: not attempted. It needs a new bitmap-level walk
  proof (a sortedness check, `BitmapOk` and `WriterForm` of the growing entry
  list, and `bitmap_values` as the concatenation of `shift key lows`). That is
  more than the remaining time allowed. The per-value path already skips both
  searches for values that come in order (`fa20920`).
- `and_len` for array × run: unchanged. It still searches the runs for each
  array value, which costs O(n log r).

### Open goals

None.

### Time

- Round 3 ran from 14:40 to about 14:50 UTC (about 15 minutes), with about 17
  proof runs.
- All three rounds together: about 100 minutes and about 96 proof runs.

## Round 4

Run × run container operations, plus the bitset `reserve_exact`. Same rules:
no contract on an existing pub item changed, everything proved, and
`bazel build //...` exits 0 before every commit.

### What was replaced, by commit

| Commit | What it was | What it is now |
|---|---|---|
| `b1610c8` | `BitsetStore::and/or/xor/andnot/copy` grew their 1,024-word `Vec` from empty | one `reserve_exact(1024)` up front |
| `536154c` | `and_len` on run × run: through `runs_cheap`/`and_len_runs` (a search in the other side per run, or the bitset path) | one two-pointer walk over both run lists, summing `hi - lo + 1` for each overlap, with no allocation (`RunStore::and_len_merge`); used for every run × run pair |
| `94cc0fa` | `and` on run × run: through the generic path (bitsets or value lists) | one two-pointer walk pushing each overlap as a run (`RunStore::and_runs`, using the new `push_run`), then `Container::from_runs`, which picks the smallest kind |
| `bf9864f` | `and_len` on array × run and run × array: a binary search over the runs for each array value | one walk over the sorted values and the runs, one pointer each (`RunStore::count_sorted`, wrapped by `ArrayStore::count_in_runs`) |
| `01eb66e` | `or` on run × run: through the generic path (bitsets, or two value lists merged) | one walk over both run lists in order of start (`RunStore::or_runs`). A pending run grows while the next run overlaps or touches it, and is pushed when the next run starts past it. Then `from_runs` |
| `e589135` | `andnot` on run × run: through the generic path | `RunStore::complement` walks the second store's runs once and pushes its gaps as runs; `RunStore::andnot_runs` is `and_runs` of the first store with that complement. Then `from_runs` |
| `6751742` | `xor` on run × run: through the generic path | `RunStore::xor_runs` is `or_runs` of the two `andnot_runs`, which is how `specs.xor` is defined. Then `from_runs` |

### Proof cost

- Proof runs: about 35 (`.dev` runs plus eight `bazel build //...` runs).
- Typical times: a `.dev` run takes 5–10 s and `bazel build //...` about 10 s.
- New proof:
  - `proofs/RunMerge.antt` (new, about 1,280 lines): about 55 lemmas on run
    lists, intervals and filters, plus the answers for `and_len_merge`,
    `push_run`, `and_runs`, `count_sorted`, `or_runs`, `complement` and
    `andnot_runs`. `or_runs` (about 300 lines) and `complement` (about 150)
    are stated pointwise (`contains`) and closed with `ext`, because
    `specs.or` is built by insertion and has no append form. Each of them
    passed on its first or second `.dev` run;
  - about 60 lines of loop invariants in `proofs/Invariants.antt`;
  - about 90 changed lines in `proofs/AndLen.antt`. Each new arm in
    `Container::and_len` renamed facts (`in-Run-store` became `-2`/`-3`,
    `in-Bitset-store-2` became `-3`), so the answers were renamed to match.
- `Container::and`, `or`, `andnot` and `xor` needed no new answer, and
  neither did `xor_runs`. `from_runs` has no `ContainerOk` ensures, so each
  new branch calls `c.check()` before it returns.
- `runs_cheap`, `and_len_runs` and `rank` are no longer called. They are still
  in the code and still proved.

### Not done, and why

- Run × run `andnot` and `xor` are not single walks. `andnot` makes one extra
  pass to build the complement, and `xor` makes four passes (two
  complements, two `and_runs`, then `or_runs`). Each pass is linear in the
  runs, so both are O(runs) with a few temporary run stores. A one-pass
  `andnot` would need a cursor partway through a run of the first side,
  which is a new invariant; it was not worth it next to the generic path
  these replace.
- Run × array `or`/`xor`/`andnot` (other than array andnot run, which already
  uses `keep_out`) still go through the generic path.

### Open goals

None.

### Time

- Round 4 ran from about 14:57 to 15:31 UTC (about 35 minutes), with about 35
  proof runs.
- All four rounds together: about 135 minutes and about 131 proof runs.

## Round 5

Array × bitset and the skewed array × array cases. Same rules: no contract on
an existing pub item changed, everything proved, and `bazel build //...` exits
0 before every commit.

### What was replaced, by commit

| Commit | What it was | What it is now |
|---|---|---|
| `a515da1` | array × bitset `and` (either order) and array `andnot` bitset: `keep_in`/`keep_out` copied the array (`to_vec`), then asked the container about each value (a `match` per value) and grew the output from empty | one test of a bit per array value, read straight from the store's slice, with the output reserved once to the array's length (`ArrayStore::and_bits`, `andnot_bits`; `keep_in`/`keep_out` call them first) |
| `1a863cf` | bitset × array `or` (either order) and bitset `andnot` array: the array became a second 8 KB bitset, then a 1,024-word pass | one reserved copy of the bitset, then the array's bits set (`insert`) or cleared (`remove`) in place (`ArrayStore::or_into`, `clear_from`) |
| `1807db7` | bitset × array `xor` (either order): through a second bitset | one reserved copy of the bitset, then each array value's bit flipped in place (`ArrayStore::flip_into`) |
| `9714e6e` | array × array `and` with one side over 64× smaller: the two-pointer merge | a binary search in the large array for each small value, output reserved once (`ArrayStore::and_search`, called by `and_vec` in either order). `and_len` already did this through `count_in` (round 3) |
| `74ff7e8` | `merge::and` and `merge::and_len` called `a.len()` and `b.len()` in the loop test at every step | both lengths are read once before the loop |

Before this round, array × bitset `and` already went through `keep_in`, which
filters by `contains`, and not through bitsets. Its costs were the copy of the
array, the per-value `match` on the container, and the regrowing output.

### Proof cost

- Proof runs: about 20 (`.dev` runs plus six `bazel build //...` runs).
- Typical times: a `.dev` run takes 5–10 s and `bazel build //...` about 10 s.
- New proof:
  - about 420 lines in `proofs/FastPaths.antt`:
    - the filter answers (`and_bits`, `andnot_bits`, `and_search`) reuse
      `filter_keep`/`filter_skip` and the existing `keep_done`/`out_done`;
    - the in-place answers (`or_into`, `clear_from`, `flip_into`) are stated
      pointwise (`contains`) with `Ascending` of the copy in the invariant, and
      closed with `ext`;
    - `flip_into` needs a case on `eqb y x`, and needs the fact that an array
      value is not among the values read before it (`take_below`, `miss`);
  - about 50 lines of loop invariants in `proofs/Invariants.antt`;
  - 10 changed lines in `proofs/Merge.antt` (renamed facts after the hoist);
  - 4 renamed goals in `FastPaths.antt`, because `keep_in`/`keep_out` gained
    a second `from_sorted`.
- Each store method states both argument orders of `or`/`xor`
  (`ensures left`/`right`), and `and_search` states both orders of `and`
  (`ensures flipped`). So the new `Container` arms needed no answer.

### Not done, and why

- `and_len` on array × bitset still counts through `Container::contains` (one
  `match` per value). A direct bit test would save little.
- The merge loops still check bounds on `a[i]` and `b[j]`, and still re-read
  both values at each step. Keeping the values across steps would change the
  loop's shape and every merge answer. I did not attempt it.

### Open goals

None.

### Time

- Round 5 ran from about 15:32 to 15:46 UTC (about 15 minutes), with about 20
  proof runs.
- All five rounds together: about 150 minutes and about 151 proof runs.

## Measured outcome and what next

The measurements after each round are in
[the task report](06a-benchmarks.md), together with its list of what the
next run should do first. That list supersedes the one below.

One round-5 change was taken back out after measuring (`02ce3d0`). The
bitset × array `or`/`xor`/`andnot` in place (`or_into`, `flip_into`,
`clear_from`) were 3–16% slower than the word-by-word path. They are no
longer called, but stay proved.

The original list, kept for the record:

- Measure again. The coordinator's "before" numbers:
  - sparse 10M IDs: 398 s;
  - dense 256 bitsets: 71 s;
  - real data: 2–40 s.
- Then, if still slow:
  - make `BitsetStore::run_count` count per word;
  - write a counting merge for `and_len` on run × run;
  - make `BitsetStore::from_sorted` set the bits a word at a time.
