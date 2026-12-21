<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06d: block writes, and the encoder's bitsets

Time box: 5 hours. Report: `docs/reports/06d-writing.md`.

Start from `main` with tasks 06a and 06b merged. Writing an existing bitmap is
where roarproof trails most: 3.7 times the fastest library's time (geometric
mean over 15 inputs), because `serialize` pushes its bytes one at a time.
`encode_sorted` leads every library, but trails the C port of its own
algorithm in one place, for the same kind of reason. Read the reports of tasks
06a and 06b, and in **`docs/design/array-run-kernels.md`** "Where we stand",
"What Rattle offers", steps 5 and 6 of "The algorithms", and "Pitfalls". Where
this brief and the notes differ, the notes win.

## Rules

As in task 06a: no contract on an existing public function or type changes,
so the proofs above a replaced body still hold; everything is proved;
`bazel build //...` exits 0 at every commit; never `unproved`,
`proved = False` or `axioms`; third-party code comes through Bazel, pinned by
hash. And:

- **Nothing else runs while you time.** No proof run, build or helper agent
  may run during a timed pass.
- **Measure your own baseline first,** on this box, before changing anything:
  the published tables come from another box of the same type. Compare your
  before and after only with each other. If `taskset` is refused, run each
  timing twice, unpinned, and report both; the review repeats them pinned.

## Other tasks run at the same time

Tasks 06d, 06e and 06f split one piece of work (`docs/design/array-run-kernels.md`)
and run on separate boxes, beside 06c. Each pushes its own branch and a person
merges them, so:

- **Yours to edit:** `src/serial.rt`, `src/encoder.rt`, and the `write_to` functions in
  `src/array.rt`, `src/bitset.rt` and `src/run.rt`, with their proofs.
- **Leave the rest of `src/` alone.** If you need a change there, make the
  smallest one that works and name it in the report.
- **New proofs go in new files,** named after what they prove. The lists that
  every task touches (`src/lib.rt`, `proofs/Lib.antt`,
  `proofs/Invariants.antt`, `specs/Lib.antt`, `specs/Lemmas.antt`): add your
  lines together in one block, and don't reorder or reformat the others'.
- **Don't edit `README.md`, `docs/bench/PROTOCOL.md` or the design notes.**
  Put the changes you would make in your report.
- Your results go in `docs/bench/results-06d/`. Save them there, and commit,
  after each step that you time: they are watched while you work.

## Part 1: where the time goes

Profile writing per container kind (dense1, sparse, runs, and the real sets),
and `encode_sorted` on dense1 and on real data. Name the largest costs before
changing anything.

## Part 2: block writes

`serialize` copies each container's body in blocks instead of pushing its
bytes one at a time, with `Vec::extend_from_bytes` and `Simd::to_le_bytes`, as
the notes describe: the bitset's words first, then the array's values, then
the run's pairs. Its contract doesn't change. Then the headers, if the profile
says they matter: many small containers make them a large share of the file.

**Target:** within 10% of the fastest library on the bitset-heavy and
run-heavy inputs, and no slower anywhere.

## Part 3: the encoder's bitsets

`write_block` (`src/encoder.rt`) builds a bitset through
`BitsetStore::insert`, one ID at a time, then writes it word by word. In task
06b that made the C port 1.76 times faster on dense1 (0.837 ns per ID against
our 1.47) and 1.43 times on real data (0.573 against 0.821). Build the 1,024
words directly from the block's IDs, then write them with Part 2's block
write. The notes give two ways to build the words: time both, and keep one.

- The contracts of `write_block`, `encode_sorted` (`exact`, `smallest` and
  `plan`) and `encode_sorted_checked` don't change.
- **Target:** within 10% of the C port on dense1 and on real data, with no
  loss on sparse and run-heavy IDs.
- Time each half (building the words, writing them) on its own.

**The encoder's run scan is sensitive to how it is compiled.** With task 06c's
kernels in the crate, `encode_sorted` takes 1.2 to 1.36 times as long on
census-income_srt, dimension_033 and weather_sept_85_srt, though its source
didn't change. While you profile it, look at what the compiler does with
`count_runs` and `write_block`'s run loop (inlining, alignment, bounds checks),
and prefer a form whose speed doesn't depend on its neighbours.

## Part 4: the encoder's arrays and runs, if there is time

The same block write for `write_block`'s array containers, and one allocation
in all: the plan's `Vec` grows as the first pass goes. Keep a change only if it
is faster.

## The report must also answer

- What is proven, with the exact `bazel` command.
- Before and after, per step, on the protocol's workloads, against every
  library build, with the size of each step's proof.
- What was dropped and why, and what it would need.
- Which files outside your list you touched, and why.
- Whether writing now matches the libraries, and what is left.
