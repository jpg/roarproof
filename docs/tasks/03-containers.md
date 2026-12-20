# Task 03: the three containers and the conversions between them

Time box: 6 hours. Report: `docs/reports/03-containers.md`.

Start from `main` with task 02b merged. This is milestone 3 in `README.md`: the
first Rattle code in the library, proved against the spec in `specs/`.

## Read first

1. The reading list in `AGENTS.md`. Read the `rattle` skill in full this time,
   and `../rattle/rattle/docs/REFERENCE.md`, sections "Invariants and models"
   and "A loop".
2. `docs/reports/02-spec.md`, above all "What milestone 3 should do first", and
   `docs/reports/02b-spec-review-fixes.md`.
3. `docs/reports/01b-dialect-spike-rerun.md`, the answer to "Which Rust
   features should our own design avoid?". Follow that list.
4. `specs/Model.antt` and `specs/Containers.antt`, and the names of the lemmas
   in `specs/Lemmas/`. Your contracts cite these.

## Rules for this milestone

- **Write it from scratch, in plain Rattle** (`.rt` files, not the Rust
  dialect), in the root crate `//:roarproof`, as modules of `src/lib.rt`.
  roaring-rs in `experiments/roaring-rs/` is a reference for algorithms, not
  for code: don't copy its text into `src/`.
- **The spec is fixed.** Don't change any definition in `specs/Model.antt`,
  `specs/Containers.antt` or `specs/Format.antt`. You may add definitions and
  lemmas in new files under `specs/` or `specs/Lemmas/`. If a definition there
  looks wrong, stop the part that needs it and say why in the report.
- **Prove as you write.** Use `bazel run //:roarproof.dev` after each edit of
  code, and `-- --only PREFIX` for one function. `.dev` doesn't check `specs/`
  (task 02b found that it passes in 0.3 s without them), so check new spec
  lemmas with `bazel build //:roarproof`.
- **Keep the build green.** At every commit, `bazel build //...` exits 0. A part
  that you can't finish stays in a file that `src/lib.rt` doesn't declare with
  `mod`, so it is kept but not built. Say so in the report. Never use
  `unproved`, `proved = False` or `axioms` to get a pass.
- **Prefer code that is easy to prove.** Checked indexing (`a[i]`) and simple
  `for` and `while` loops with invariants, not iterator chains or closures.
  Where a fast algorithm costs a long proof, write the simple one (a linear
  scan is fine here) and list it for milestone 6 in the report.
- **`#[total]` wherever the library allows it.** Functions that grow a `Vec`
  can't be total, because allocation can fail (see `Vec::insert`'s
  `panics_only_if`). Give those an `ensures` without `#[total]`.

## The design

This design is a recommendation. If Rattle makes part of it awkward, change it,
and say what you changed and why.

**Three stores, with structural invariants only.** No store limits how many
values it holds; the `Container` below does that.

- `ArrayStore`: a `Vec<u16>`, strictly increasing (`specs.Ascending`).
- `BitsetStore`: 1,024 `u64` words (a `Box<[u64; 1024]>`, or a `Vec<u64>`
  whose invariant says its length is 1,024), and a `u32` count of the values,
  with the invariant that the count is `length (words_values 0 words)`.
- `RunStore`: a `Vec<(u16, u16)>` of runs `(start, length minus one)`, as the
  spec stores them, with the invariant `specs.RunsOk`.

Give each store a `Model` whose value is the spec's `Container`
(`specs.array …`, `specs.bitset …`, `specs.run …`), so that contracts, the
bitmap of milestone 4 and the encoder of milestone 5 all speak of the same
values. Contracts then read through `specs.values`.

**`Container`**: one of the three stores, with the spec's invariants
`specs.ContainerOk` (an array holds at most 4,096 values and a bitset more than
4,096) and `specs.ContainerWriterForm` from task 02b (a run container has at
most 2,047 runs). Then every container the library makes is already in the form
that `encode` writes unchanged (`normalize_id`), which milestone 5 needs. If an
enum can't carry these invariants, make `Container` a struct with the enum as
its field and the invariants as a `ghost` field.

## The parts, in order

Commit after each one. If time runs out, stop at the end of a part.

### 1. `ArrayStore`

- `new`, `len`, `contains(x: u16) -> bool`, `insert(x: u16) -> bool` (true if
  `x` was new), `remove(x: u16) -> bool` (true if `x` was there).
- Contracts, for example: `specs.values self.new ≡ specs.add x (specs.values
  self.old)`, and `result ≡ not (specs.contains (specs.values self.old) x)`. The
  same shape for `remove`; `result ≡ specs.contains (specs.values self.now) x`
  for `contains`; `result ≡ length (specs.values self.now)` for `len`.
- Find the position with the library's `binary_search`, whose `finds` clause
  holds on a sorted slice, or with a loop of your own. Then `Vec::insert` and
  `Vec::remove`, whose contracts use `take` and `drop`.
- Put `by_cond` and `all_mono` in the default tactic's rule set early.

### 2. `BitsetStore`

- The same five functions, with the same contracts.
- Value `x` is bit `x % 64` of word `x / 64`. State and prove, in a new
  `specs/Lemmas/Bits.antt`, what `specs.words_values` makes of one bit:
  membership, and the effect of setting and clearing a bit on the values. These
  lemmas are most of this part's work. `native.Bits` has `test_bit` and its
  laws (see the `rattle` skill's table).
- `insert` and `remove` update the count.

### 3. `RunStore`

- The same five functions, with the same contracts.
- `insert` has four cases: `x` is already in a run; it joins two runs; it
  extends one run; or it is a new run `(x, 0)`. `remove` can shorten a run,
  split it in two, or delete it. Prove that each keeps `specs.RunsOk`.
- `len` sums `length + 1` over the runs. A loop is fine.

### 4. Conversions

Each one keeps the values: `specs.values result ≡ specs.values self.now`.

- `ArrayStore::to_bitset`, `BitsetStore::to_array`
- `ArrayStore::to_runs`, `BitsetStore::to_runs`
- `RunStore::to_array`, `RunStore::to_bitset`

### 5. `Container`

- `contains`, `len`, `insert` and `remove`, with the same contracts as the
  stores, and `specs.ContainerOk` kept.
- `insert` into an array that would hold 4,097 values converts it to a bitset;
  `remove` from a bitset that would hold 4,096 converts it to an array. A run
  container stays a run container, unless an `insert` or `remove` would give it
  2,048 runs: then it becomes an array or a bitset, as `specs.normalize_runs`
  does.
- `optimize(self) -> Container`: the smallest of the three by the format
  spec's sizes (array `2 × cardinality` bytes, bitset 8,192, run
  `2 + 4 × runs`), keeping the values. Prove too that a run container chosen
  this way has at most 2,047 runs, so that it is in `WriterForm` (task 02b).

## Not in this task

Iteration, operations between two containers (`and`, `or`, `andnot`, `xor`),
the bitmap itself and the portable format are milestones 4 and 5. Note anything
that you find for them in the report.

## The report must also answer

- What is proven, with the exact `bazel` command, and which parts are kept
  out of the build.
- How the design differs from the one above, and why.
- Which spec lemmas you added, and which ones were the hard part.
- What the proofs cost: proof runs, a typical run's time, and the longest one.
- Which simple algorithms should be made faster in milestone 6.
- What milestone 4 should do first.
