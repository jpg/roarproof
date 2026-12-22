<!-- SPDX-License-Identifier: Apache-2.0 -->
# roarproof as a Bazel module

**What changed.** `MODULE.bazel` now names the module `roarproof`, version
`0.1.0`, so other projects can depend on it with `bazel_dep`. Everything that
only the benchmarks need (`rules_rust`, `rules_go`, `gazelle`, their toolchains,
CRoaring and the data sets) is a dev dependency, which Bazel leaves out of the
projects that depend on roarproof. Rattle itself still brings in `rules_rust`.
[Issue 5](https://github.com/jpg/roarproof/issues/5) asked for both.

**What was checked,** with Bazel 9.3.1 and Rattle at `3237c1496`. These commands
load and analyse the targets. They don't build them or check a proof.

- In this repository, `bazel build --nobuild //...` analyses the same 23 targets
  and 9,853 configured targets as before, with `--lockfile_mode=error`.
- In an empty project beside this one, with the lines from
  [the guide](../using-roarproof.md#adding-it-to-a-project),
  `bazel build --nobuild @roarproof//:roarproof` works, and `bazel mod graph`
  shows no `rules_go` or `gazelle`.

The machine couldn't reach `bcr.bazel.build`, so Bazel read the same registry
from its GitHub repository. In `MODULE.bazel.lock` only the entry for Rust's
crates changed.

**Proofs:** none run, because no source, spec or proof changed. There are no open
goals.

**Next:** run `bazel build //...` on a proof machine before making a release.
