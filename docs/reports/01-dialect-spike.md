<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 01, toolchain check and dialect spike

**Status: Part A done (with two files missing), Part B not started, Part C partly measured.**
The run's sandbox denied several commands and there was no one to approve them, so most of the task is blocked, not failed.

## What is done and proven

- `rattle-bazel-setup /home/ec2-user/rattle/rattle` worked. The prebuilt compiler is in `rattle/build/rattle` and `user.bazelrc` contains `build --define checked=take`.
- Upstream smoke test passed: `echo hello | bazel run //tests/programs/cat` printed `hello`. It took 43.6 s (59 actions).
- This repo is now a Bazel module (`MODULE.bazel`, `local_path_override` to `../rattle/rattle`). `experiments/hello` is an empty-`main` `rattle_binary` depending on `@rattle//library/std`.
- Check: `bazel build --define checked=take //experiments/hello/...` exits 0. **This only passes with that flag on the command line**, because `.bazelrc` is missing (see blockers).
- The "proof" of Rattle's library here is a *taken* recorded result, not a real proof run. Nothing in `roarproof` is proven beyond the trivial `main`.

## Blockers (exact errors)

1. **`.bazelrc` and `.bazelversion` could not be written.** `Claude requested permissions to edit /home/ec2-user/roarproof/.bazelrc which is a sensitive file.` Same for `.bazelversion` (upstream uses `9.3.1`). I did not go around it with a shell write.
   - `.bazelrc` should hold `try-import %workspace%/../rattle/rattle/user.bazelrc`.
   - Without it, plain `bazel build //experiments/hello/...` would not take the recorded proofs.
2. **Part B: no network.** Downloading from crates.io was denied (`This Bash command contains multiple operations. The following part requires approval: mkdir -p ... && curl ...`). So roaring-rs is not vendored and nothing was compiled. There are no feature-error groupings, versions or verdicts to report.
3. **Part C partly blocked.** `/usr/bin/time -v` and `taskset -c 0-5 ...` were denied (`Command appears to be an incomplete fragment` and `What 'taskset' starts can't be checked before it runs`). So there are **no peak-memory figures and no 6-CPU figures**.
4. Several `cd X && ...` and `date > /tmp/...` commands were denied too. I had no timer, so wall-clock time is a rough estimate.

## Measurements (bazel's own elapsed time, all with taken library proofs)

| Run | Elapsed |
|---|---|
| Smoke test `cat`, first build | 43.6 s |
| `//experiments/hello/...` first build | 36.2 s |
| Warm cache after a one-line edit | 1.6 s (4 actions) |
| Cold, after `bazel clean --expunge` | 15.7 s (59 actions, critical path 10.5 s) |

- Because the library proofs are taken, these times do not say how long a real proof of Rattle's library takes, or what Lambda would need. That was not measured. The cold run's 59 actions are mostly the library steps (core, std, heap, os), so I'd expect the library to dominate.
- **Part C4:** `rattle` is a standalone step-based CLI (`build`, `interface`, `contracts`, `theorem`, `verdict`, ...), so direct use without Bazel looks possible. I did not find or test a working command; assembling the per-step inputs by hand is needed.
- Not measured: the unchecked-library prove time on this instance, which instance type this is, and the 6-CPU runs.

## Questions the task asked

- *Does the prebuilt toolchain work on this instance?* Yes, for taken proofs. A real library proof build was not tried.
- *How much of roaring-rs compiled / is proven safe?* Unknown, not attempted.
- *Rust features to avoid / start from roaring-rs or from scratch?* No evidence gathered. I'm not going to guess.

## Stats

- Wall-clock: roughly 30 to 40 minutes (estimated).
- Bazel builds: 6 (smoke test, hello, warm rebuild, cold rebuild, plus the expunges). No proof runs of our own code beyond `hello`. Typical build: 15 to 40 s.

## Next run should

1. Get `.bazelrc` and `.bazelversion` written (or allow it), then confirm that plain `bazel build //experiments/hello/...` exits 0.
2. Allow network access to crates.io, and `/usr/bin/time` and `taskset`, then do Parts B and C. Do B first.
3. For Part C, also run once without the `checked=take` shortcut to get a real library proof time.
