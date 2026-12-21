<!-- SPDX-License-Identifier: Apache-2.0 -->
# Task 06f: runs, and mixed pairs of containers

Time box: 6 hours. Report: `docs/reports/06f-run-and-mixed-kernels.md`.

Start from `main` with tasks 06a, 06b and **06c** merged: this task builds on
06c's bitset kernels. On real data, our worst successive operations are on the
sets that mix container kinds: census-income (`and` 6.2 times the fastest
library's time, `andnot` 6.0, the count 4.1) and weather_sept_85 (`andnot`
4.6, `and` 4.4). Read the reports of tasks 06a (with
`docs/reports/06a-part4-notes.md`) and 06c, and
**`docs/design/array-run-kernels.md`**, of which step 4 of "The algorithms" is
yours. Where this brief and the notes differ, the notes win.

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

- **Yours to edit:** `src/run.rt`, `src/container.rt`, and in `src/array.rt` the
  functions that take a bitset or runs (`and_bits`, `andnot_bits`, `or_into`,
  `flip_into`, `clear_from`, `count_in_runs`, `count_in`), with their proofs.
  Array with array is task 06e's, and `write_to` is 06d's.
- **Leave the rest of `src/` alone.** If you need a change there, make the
  smallest one that works and name it in the report.
- **New proofs go in new files,** named after what they prove. The lists that
  every task touches (`src/lib.rt`, `proofs/Lib.antt`,
  `proofs/Invariants.antt`, `specs/Lib.antt`, `specs/Lemmas.antt`): add your
  lines together in one block, and don't reorder or reformat the others'.
- **Don't edit `README.md`, `docs/bench/PROTOCOL.md` or the design notes.**
  Put the changes you would make in your report.
- Your results go in `docs/bench/results-06f/`. Save them there, and commit,
  after each step that you time: they are watched while you work.

## Part 1: where the time goes

Profile the successive workload on census-income, weather_sept_85, their
`_srt` versions and the dimension sets, per pair of container kinds: how many
pairs of each kind, and what each costs, against the fastest library. Name the
three largest costs before changing anything.

**First, a loose end from task 06c** (its report's "Review notes"). Its bitset
kernels are about twice as fast in the cache, but 8–9% *slower* than the scalar
loops they replaced over 256 pairs of containers, which is bound by memory. The
count is slower too, and it allocates nothing. Find out why (prefetching, the
order of the loads, the bounds checks, the zeroed result), and fix it if the
fix keeps the gain in the cache. `src/kernels.rt` is yours for this. Take at
most an hour.

## Part 2: array with bitset

`or`, `xor` and `andnot` copy the bitset's words once, then set, flip or clear
the array's bits a word at a time, without the temporary 8 KiB bitset. It must
beat 06a's copy-and-insert, which was slower than the temporary bitset.
`and` and the count test one bit per value: look at what the profile says.

## Part 3: runs

- run with run, `andnot` and `xor`: one walk over both run lists;
- array with run: one forward pass over both, for the operations that build a
  result (06a's `and_len` already works this way);
- run with bitset, if the profile puts it in the top three.

**Target:** within 1.5 times the fastest library on every operation on
census-income and weather_sept_85.

Each algorithm is proved, and measured on its own.

## The report must also answer

- What is proven, with the exact `bazel` command.
- Before and after, per step, on the protocol's workloads, against every
  library build, with the size of each step's proof.
- What was dropped and why, and what it would need.
- Which files outside your list you touched, and why.
