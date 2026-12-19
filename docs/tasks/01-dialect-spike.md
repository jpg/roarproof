# Task 01: toolchain check and the roaring-rs dialect spike

Time box: 6 hours. Report: `docs/reports/01-dialect-spike.md`.

## Why

Before designing our own library, find out how far existing Rust gets through
Rattle's Rust dialect (`../rattle/rattle/tests/dialect/README.md`). A `.rs`
crate that compiles gets memory-safety proofs with no contracts written. Whatever
fails tells us which Rust features our own design must avoid.

## Part A: the toolchain (do this first, stop if it fails)

1. Confirm the prebuilt compiler from rattleup is installed (`~/.rattle/bin`).
   Read rattleup's `docs/HOW-IT-WORKS.md` and use `rattle-bazel-setup` to put the
   prebuilt compiler and library proofs into `../rattle`, as it describes.
2. From `../rattle/rattle`, run upstream's smoke test:
   `echo hello | bazel run //tests/programs/cat`.
3. Make this repo a Bazel module that depends on Rattle, following
   `../rattle/rattle/tests/outside` (`MODULE.bazel` with a `local_path_override`
   to `../rattle/rattle`, plus `.bazelrc`). Add a trivial verified crate under
   `experiments/hello` and get `bazel build //experiments/hello/...` to exit 0.
4. Record how long each step took.

If any step fails and you can't fix it within an hour, stop and write the
report with the exact errors.

## Part B: roaring-rs through the Rust dialect

1. Vendor the latest roaring-rs release from crates.io into
   `experiments/roaring-rs/`, keeping its licence files. Use no optional
   features (no `serde`, no `simd`). Note its version and any dependencies.
2. Build it as a `rattle_library` with its `.rs` files unchanged. Dependencies
   that aren't in Rattle's library need to be vendored the same way or stubbed;
   record which.
3. For every compile error, record the file, the Rust feature involved, and
   whether `../rattle/rattle/docs/GUIDE.md#what-is-missing` or
   `../rattle/rattle/docs/REFERENCE.md` already lists it as unsupported. Group
   them by feature in the report.
4. If it compiles, run the full proof build and record the verdict, the open
   goals and the time it took.
5. Only if a few small, isolated changes would get it to compile, make them in a
   separate commit and say exactly what changed and why. Don't rewrite it.

## Part C: could proof checks run on Lambda?

We may move the agents to a Mac and send each proof check to an x86 Lambda
function instead of keeping this box up. Lambda gives at most 10,240 MB of
memory, about 6 vCPUs, a 15-minute timeout and 10 GB of `/tmp`. Measure, with
`/usr/bin/time -v`:

1. Peak memory and wall-clock time of `bazel build //experiments/hello/...`
   with a warm Bazel cache, after a one-line edit.
2. The same with a cold cache (`bazel clean --expunge` first), and how much of
   that time is Rattle's library rather than our crate.
3. The same two runs with `taskset -c 0-5` and 6 jobs, to approximate Lambda's
   CPU.
4. Whether the `rattle` executable can check one of our crates directly,
   without Bazel, given the prebuilt library from `rattle-bazel-setup`. If so,
   give the exact command.

## The report must also answer

- Does the prebuilt toolchain work on this instance type, and how long does a
  first proof build of Rattle's library take here?
- How much of roaring-rs compiled, and how much was proven safe?
- Which Rust features should our own design avoid?
- Would it be faster to start from roaring-rs (adding contracts to it) or to
  write our containers from scratch against our own spec? Give your reasoning.
