<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 03, the three containers and the conversions between them

**Status: done.** All five parts are in the build and proven:

- ArrayStore, BitsetStore and RunStore;
- the six conversions;
- `Container`, with `new`, `check`, `contains`, `len`, `insert`, `remove` and `optimize`.

No file is kept out of the build. No file has a hole, `axioms`, `unproved` or `proved = False`; a `grep` over `src/`, `proofs/` and `specs/` finds none. I didn't change `specs/Model.antt`, `specs/Containers.antt` or `specs/Format.antt`, nor the existing lemma files (`git diff 49d535b HEAD` on them is empty).

## How to check it

```
bazel build //...            # exits 0: the code, its proofs and specs/
bazel build //:roarproof     # the crate alone: exits 0
```

`infra/scripts/measure.sh cold //...` took 18.4 s and exited 0. A warm build takes about 4 s.

To check that the build really checks the new code, I planted one bug at a time and saw `bazel build` refuse each, naming the goal it couldn't prove. Then I reverted each.

| Bug | Goal that failed |
|---|---|
| `ArrayStore::insert` returns true on a duplicate | refused (an earlier run, before this session's summary; I don't have the goal name) |
| `BitsetStore::remove` without `count -= 1` | refused (the same) |
| RunStore front-shortening keeps the old length | refused (the same) |
| `Container::insert`: `a.len() <= 4096` (an array could reach 4,097) | `invariant_of-self` |
| `Container::remove`: converts at 4,098, not 4,097 | two `invariant_of-self` goals |
| `Container::insert`: run limit `<= 2048` | `invariant_of-self-then-runs_len-le2048` |
| `Container::insert`: the bitset arm returns `true` | `returns-clause-fresh` |
| `from_runs`: picks runs at `2 + 4n < other + 8` with `n <= 2048` | the invariant, plus the `writer`, `array_size` and `bitset_size` clauses |

Earlier I also added a false lemma to a spec file twice, and the build refused it both times. So `bazel build` checks `specs/`, including the new files.

## What is proven

Every contract below is in the source, and `bazel build //...` proves it.

### ArrayStore (`src/array.rt`)

The field is `vals: Vec<u16>`, with the ghost invariant `sorted: specs.WellFormed 65536 vals`. The model is `specs.array vals`.

| Function | Total | Contract |
|---|---|---|
| `new` | yes | `values result ≡ []` |
| `check` | yes | `IsArray self.now` |
| `len` | yes | `result ≡ length (values self.now)` |
| `contains` | yes | `result ≡ contains (values self.now) x` |
| `insert` | no (`Vec::insert`) | `values self.new ≡ add x (values self.old)`; `result ≡ not (contains (values self.old) x)` |
| `remove` | yes | `values self.new ≡ remove x (values self.old)`; `result ≡ contains (values self.old) x` |
| `to_bitset`, `to_runs` | no | `values result ≡ values self.now` |

### BitsetStore (`src/bitset.rt`)

The fields are `words: Vec<u64>` and `count: u32`. The ghost invariants are `shape: length words ≡ 1024` and `counted: count ≡ length (words_values 0 words)`. The model is `specs.bitset words`.

| Function | Total | Contract |
|---|---|---|
| `new` | no (`vec![0; 1024]` allocates) | `values result ≡ []` |
| `check` | yes | `IsBitset self.now` |
| `len`, `contains`, `insert`, `remove` | yes | the same contracts as ArrayStore |
| `to_array`, `to_runs` | no | `values result ≡ values self.now` |

### RunStore (`src/run.rt`)

The field is `runs: Vec<(u16, u16)>`, with the ghost invariant `ok: specs.RunsOk runs`. The model is `specs.run runs`.

- **Total:** `new`, `check` (`IsRun self.now`), `len`, `contains`, and `runs_len`, which ensures both `result ≡ length (runs_of self.now)` and `result ≡ run_count (values self.now)`.
- **Not total:** `insert` and `remove` (`Vec::insert`), with the same contracts as ArrayStore, and `to_array` and `to_bitset`.
- **Insert's four cases,** in `insert_at`: join two runs, extend the previous run, extend the next run, or add a new run `(x, 0)`.
- **Remove's four cases,** in `remove_at`: delete a run of one value, shorten it at the front, shorten it at the back, or split it in two.

Each case is proved to keep `RunsOk` and to add or remove exactly `x`.

### Container (`src/container.rt`)

```
pub enum Store { Array(ArrayStore), Bitset(BitsetStore), Run(RunStore) }
pub struct Container {
    store: Store,
    ghost ok: { specs.ContainerOk store },
    ghost writer: { specs.ContainerWriterForm store },
}
```

Both `Store` and `Container` have the model `specs.Container` (each `λ s. s`).

- **Total:** `new` (an empty array), `check` (ensures `ContainerOk self.now` and `ContainerWriterForm self.now`), `contains` and `len`.
- **`insert` and `remove`** have the stores' contracts, and keep both invariants:
  - an array of 4,096 values that gets a new value becomes a bitset;
  - a bitset of 4,097 values that loses one becomes an array;
  - a run store that reaches 2,048 runs after an `insert` or `remove` becomes an array if it holds at most 4,096 values, else a bitset, as `specs.normalize_runs` chooses.
- **`optimize(self) -> Container`** ensures:
  - `values { values result ≡ values self }`
  - `writer { ContainerWriterForm result }`: a run container that it picks has at most 2,047 runs.
  - `run_size { size_of result ≤ 2 + 4 * run_count (values self) }`
  - `array_size { length (values self) ≤ 4096 → size_of result ≤ 2 * length (values self) }`
  - `bitset_size { size_of result ≤ 8192 }`

  `size_of` (array `2 × card`, bitset 8,192, run `2 + 4 × runs`) and `run_count`, the number of maximal runs of an ascending list, are new definitions in `specs/Lemmas/Optimize.antt`. `run_count_runs` proves that a `RunsOk` list has exactly `run_count` of its values runs, so a run store with those values can't have fewer runs.

  `optimize` gets 2,047 at most because it picks runs only when `2 + 4n` is less than the smaller of the array and bitset sizes, which is at most 8,192.

## How the design differs from the task's, and why

1. **Linear search, not `binary_search`.** Both `ArrayStore::search` and `RunStore::search` are linear scans. Their contracts (`Below`/`After` for arrays, `Hit`/`Miss` for runs) say where `x` is or would go, and the insert and remove proofs work from those. Listed for milestone 6.
2. **`check(&self)` on every store, and on `Container`.** A container sees only a store's model, not its private invariant, so it can't prove `ContainerOk` alone. Each store has a total method that does nothing, and whose contract states what the invariant means for the model:
   - `IsArray`: an array container with well-formed values;
   - `IsBitset`: a bitset container of 1,024 words, each below 2^64;
   - `IsRun`: a run container with good runs.

   These are defined in `specs/Lemmas/Stores.antt`. The container calls `check` after each change to a store. `Container::check` does the same for milestone 4's bitmap.
3. **`let _ = self.field.len();` in four conversions and in `check`.** A method that never reads a field doesn't get `invariant_of-self`. The scans in `BitsetStore::to_*` and `RunStore::to_*` call only `self.contains`, so they read a field once, with a comment saying why.
4. **RunStore `insert` and `remove` are split into private helpers.**
   - `insert_at(i, x)` requires `Miss x i` and `remove_at(i, x)` requires `Hit x i`, and each is proved apart.
   - `joins_prev` and `joins_next` (total) say whether `x` touches run `i - 1` or run `i`.
   - This keeps each proof goal to one case.
5. **BitsetStore is a `Vec<u64>` with `length ≡ 1024` in its invariant,** not a `Box<[u64; 1024]>`.
   - A total `bit(j)` helper gives `2 ^ j`.
   - `remove` clears the bit with `^` once it knows the bit is set.
   - `All (λ w. w < 2^64)` isn't an invariant: `check` reads it from the library's `Vec<u64>` facts (`all_of_at`).
6. **Conversions reuse `insert`.**
   - From an array, the values are inserted in order. The invariant is `values out ≡ take i vals` (`take_add`).
   - From a bitset or runs, each of `0..65536` is tried with `contains`. The invariant is `values out ≡ filter (contains V) (interval 0 j)` (`filter_next_in` and `filter_next_out`), and at the end `filter_interval_wf`.
   - These are slow; see milestone 6.
7. **`optimize` builds a run store first,** and then `from_runs` picks the kind. This holds for every input, even an array that stays an array. It was the shortest proof, since `runs_len` gives the run count.
8. **What the container's contract doesn't say.** Its `insert` and `remove` don't state that the new container *equals* `specs.normalize_runs rs`. That would need the bitset's words to equal `to_bitset (values)`, a uniqueness lemma that I didn't prove. They state, instead, the same values and both invariants. That is what `normalize_id` needs in milestone 5.

## Spec lemmas added

All are proven. These files are new, and `specs/Lemmas.antt` gained their `pub mod` lines.

| File | Contents |
|---|---|
| `specs/Lemmas/Arrays.antt` | `Below`, `After`; search facts (`below_next`, `end_absent`, `past_absent`, `found_contains`); edits (`add_found`, `add_end`, `add_past`, `after_add`, `remove_found`, `remove_absent`, `after_absent`) |
| `specs/Lemmas/Bits.antt` | One bit: `word_in`, `words_in`, `bitset_member`, `member_at`; `set_bit_values`, `clear_bit_values`, `insert_bit`, `remove_bit`; masks (`one_shift`, `mask_test`, `mask_zero`, `mask_nonzero`); counts (`length_add_absent`, `length_remove_present`, `add_present`); `words_zero`, `words_wf` |
| `specs/Lemmas/Runs.antt` | `runs_of`, `AllRuns`, `EndsBelow`, `Hit`/`Miss`; `runs_values_append`, `ends_next`, `hit_contains`, `miss_absent`, `count_next`, `count_bound` |
| `specs/Lemmas/RunEdits.antt` | The run-list algebra: `ok_split`/`ok_join`, `split_at`, `take_set`/`drop_set`, `add_between`, `remove_interval`, `ins_values`, `rem_values`, gaps; and `ins_new`, `ins_prev`, `ins_next`, `ins_merge` |
| `specs/Lemmas/RunRemove.antt` | `rem_whole`, `rem_front`, `rem_back`, `rem_split` |
| `specs/Lemmas/Convert.antt` | `add_last`, `take_add`, `interval_snoc`, `filter_next_in`, `filter_next_out` |
| `specs/Lemmas/Stores.antt` | `words_of`, `IsArray`, `IsBitset`, `IsRun`, `all_of_at` |
| `specs/Lemmas/Optimize.antt` | `size_of`, `starts_with`, `run_count`, `run_count_interval`, `run_count_runs` |

**The hard parts:**

- **The run-list algebra** (`RunEdits.antt`, `RunRemove.antt`). Each edit replaces one run, or one gap, inside `take i rs ++ … ++ drop (k) rs`. Every case needed `RunsOk` split at that point and joined again, plus `runs_values` of an append.
  - `++` groups left in AnTT, so terms often had to be reassociated by hand (`append_assoc`).
  - `ins_prev` turned out to need `x < 65536` as a hypothesis, so that the extended run still ends below 2^16.
- **`set_bit_values`** in `Bits.antt`: the values of a word after `w | 2^j`. It goes by `ext`, with explicit `ltb` facts for `grind`.

The conversion and `optimize` lemmas went through almost at once. The default tactic proved every goal of `Container` with no hand proof at all, because the `Bits` and `Model` lemmas are in `default_tactic`.

## Open goals and blockers

None. Every goal is proven, and nothing is kept out of the build.

## Time and proof runs

- **Wall clock:** about 50 minutes, from 04:00 UTC (the branch timestamp) to 04:50 UTC by `date`.
- **Proof runs:** about 80, counting `bazel run //:roarproof.dev` and `bazel build` together.
- **Typical run:** a `.dev` run took 3–6 s, and a warm `bazel build //...` took 4–7 s.
- **Longest run:** about 30 s, for the first full builds and the builds that checked spec files. A cold `bazel build //...` of the finished crate takes 18.4 s.

## What milestone 6 should make faster

| Where | Now | Better |
|---|---|---|
| `ArrayStore::search` | linear scan | binary search (the library's `binary_search` has a `finds` clause) |
| `RunStore::search`, so its `contains`, `insert` and `remove` | linear scan over runs | binary search on run starts |
| `RunStore::len` and `Container::len` for runs | sums the runs on every call | keep a count, as the bitset does |
| `BitsetStore::to_array`, `to_runs` | try all 65,536 values; each `ArrayStore::insert` also scans | walk the words (trailing zeros), and push to the end |
| `RunStore::to_array`, `to_bitset` | try all 65,536 values, each `contains` linear in the runs | write each interval out, or fill whole words |
| `ArrayStore::to_runs` | one `RunStore::insert` (a linear search) per value | one pass that extends or pushes runs |
| `ArrayStore::to_bitset` | one `insert` per value | fine as it is (O(1) each), apart from the call |
| `Container::optimize` | always builds a run store first | count runs directly: one pass on an array, and per word for a bitset |
| `Container::insert` into an array of 4,096 | builds the bitset by `to_bitset` | fine (rare), but could share the scan |

## What milestone 4 should do first

1. **Start the bitmap on `Container`'s public API only:** `new`, `check`, `contains`, `len`, `insert`, `remove` and `optimize`.
   - `BitmapOk` needs, for each entry, `ContainerOk` and a non-empty container. `WriterForm` needs `ContainerWriterForm`.
   - Call `c.check()` after each change to an entry, to get both facts, just as `Container` does with its stores.
   - Get "not empty" from `len`, and drop an entry whose container becomes empty after `remove`.
2. **Copy the patterns:**
   - Put each loop invariant in `proofs/Invariants.antt`, over `take i` or `filter … (interval 0 j)`.
   - Export a private invariant to a holder through a no-op `check`.
   - In a method that reads no field, `let _ = self.field.len();` makes `invariant_of-self` known.
3. **Watch out for methods that call only other methods on `self`.** They read no field, so their goals don't know the struct's invariant: see design difference 3.
4. **Keep `default_tactic` growing.** With the right lemmas in it, whole functions (all of `Container`) prove with no hand-written answer.
5. **Iteration and the operations between two containers** (`and`, `or`, `andnot`, `xor`) are milestone 4 or 5. The simplest proof is through the conversions here: run the operation on two bitsets or two arrays, then normalize. Specialised kernels can wait for milestone 6.
