# Working in roarproof

roarproof is a Roaring bitmap library written in Rattle, with machine-checked
proofs that it behaves like a mathematical set of 32-bit integers. Read
`README.md` for the goals and what is proved so far.

## Before you write any Rattle or AnTT

Rattle is not Rust, and AnTT is not Lean or Agda. Upstream Rattle is checked out
at `../rattle` (pinned to commit `3237c1496`). Read, in this order:

1. `../rattle/AGENTS.md`
2. `../rattle/skills/rattle/SKILL.md` (and its `references/` as needed)
3. `../rattle/skills/antt/SKILL.md` before writing any `.antt` file
4. `../rattle/rattle/docs/GUIDE.md` once

Search long documents by heading; don't read them whole.

## Rules

- **Never get a pass by weakening a contract,** strengthening a `requires`, or
  adding `proved = False`, `unproved`, `axioms` or `--unproved`. If something
  can't be proved, leave the goal open and say why in your report.
- **Never edit `../rattle`.** The one exception is running `rattle-bazel-setup`,
  which puts the prebuilt compiler and library proofs there. If upstream has a
  bug or a missing lemma, state the lemma in this repo and prove it here, or
  record the blocker in your report.
- **`bazel build` exiting 0 is the only verdict.** `.dev` targets are for
  iterating and give no verdict.
- **Commit small and often** on the current branch, with messages that say what
  is now proven. Don't push and don't switch branches: the runner pushes your
  branch when you finish.
- **Stay inside your task.** If you find work that belongs to another milestone,
  note it in your report instead of doing it.
- **Behaviour comes from the specs,** not from other implementations. CRoaring,
  roaring-rs and the Roaring format spec are references for design and testing.
- **Licence.** New files carry `SPDX-License-Identifier: Apache-2.0`. Anything
  copied from another project keeps its own licence files, under `experiments/`.

## Every run ends with a report

Write `docs/reports/<task-name>.md` and commit it, even if you got nowhere. It
must include:

- what you did, and what is now proven (with the exact `bazel` command that
  checks it)
- every open goal or blocker, with the error text
- wall-clock time spent, how many proof runs you made, and how long a typical
  proof run took
- what the next run should do first
