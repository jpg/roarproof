# Task 01b: finish the dialect spike (Parts B and C)

Time box: 6 hours. Report: `docs/reports/01b-dialect-spike-rerun.md`.

Task 01 (`docs/tasks/01-dialect-spike.md`) did Part A and was then blocked by
refused commands. Read its brief and `docs/reports/01-dialect-spike.md` first.
This run does its Parts B and C, and answers the questions its brief lists
under "The report must also answer". Follow that brief for anything this one
doesn't change.

## What has changed since task 01

- `.bazelrc` now takes `../rattle/rattle/user.bazelrc`. First check that plain
  `bazel build //experiments/hello/...` exits 0 with no `--define` on the
  command line. If it doesn't, fix that first and say how.
- The runner allows ordinary file and shell commands. Run one simple command
  per call: no `&&` chains and no redirects to `/tmp`. Write files with the
  Write tool, which creates folders. A refused command means finding an
  allowed way, not stopping.
- Timed builds go through `infra/scripts/measure.sh MODE TARGET`, with `MODE`
  one of `warm`, `cold`, `warm6`, `cold6`. It prints peak memory and wall
  clock from `/usr/bin/time -v`; the `6` modes run on 6 CPUs with 6 jobs. Read
  the script before you use it.
- The task 02 spec may be merged into `main` by now or not. Don't depend on it,
  and don't edit `specs/`.

## Part B: roaring-rs through the Rust dialect

Do this first; it matters more than Part C.

1. Find the latest roaring-rs release through the crates.io API, then download
   the `.crate` file with `curl` (a `.crate` is a `.tar.gz`) and unpack it into
   `experiments/roaring-rs/`. Keep its licence files. Record the version and its
   dependencies.
2. Then follow Part B, steps 2 to 5, of task 01's brief. Group the compile
   errors by Rust feature, and note for each whether Rattle's `GUIDE.md` or
   `REFERENCE.md` already lists it as unsupported.
3. Commit after each step that changes files.

## Part C: could proof checks run on Lambda?

Do the `cold` runs last, since they empty the Bazel cache.

1. With `measure.sh`, the four runs on `//experiments/hello/...`: `warm` after
   a one-line edit, `cold`, `warm6` after another edit, and `cold6`. Give each
   run's peak memory and wall clock in a table.
2. If Part B left anything that builds, the same four runs on it.
3. Task 01's figures all took the prebuilt library proofs (`checked=take`).
   Find out from `../rattle` and from rattleup's `docs/HOW-IT-WORKS.md` how to
   build with the library actually checked, and run that once with
   `timeout 2h`. If it hits the limit, report that and how far it got. Say
   which instance type you are on and its CPU count (`nproc`).
4. Part C step 4 of task 01's brief: whether `rattle` can check one crate
   directly, without Bazel. If it can, give the exact command and run it on
   `experiments/hello`.

## The report must also answer

- How much of roaring-rs compiled, and how much was proven safe?
- Which Rust features should our own design avoid?
- Would it be faster to start from roaring-rs, adding contracts to it, or to
  write our containers from scratch against our own spec? Give your reasoning.
- Could a proof check fit Lambda: 10,240 MB, about 6 vCPUs, 15 minutes and
  10 GB of `/tmp`? Answer for a warm build and a cold one.
- Which commands were refused, with the exact message, so the allowlist can be
  fixed.
