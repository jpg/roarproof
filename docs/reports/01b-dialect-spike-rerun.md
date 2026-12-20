<!-- SPDX-License-Identifier: Apache-2.0 -->
# Report: task 01b, the dialect spike's Parts B and C

**Status:** Part B is done. roaring-rs 0.12.0 compiles in Rattle's Rust dialect after three small changes, and all but 11 of its roughly 600 functions are proved safe. The build still fails: 11 functions keep open goals, and the `cfg(test)` build needs `proptest`. Part C is done (only the cold 6-CPU run on roaring-rs is missing, for want of `--keep_going`). With the prebuilt library proofs taken, a proof check fits Lambda comfortably, warm (3–21 s, about 2 GB) and cold (17–31 s, 2.6 GB). Proving Rattle's library itself fits Lambda's time (355 s on 6 CPUs) but not, safely, its memory: about 9 GB above idle against 10,240 MB.

Nothing about roaring-rs is *proven* yet in the sense that counts here, because `bazel build //experiments/roaring-rs:roaring` exits 1. What exits 0 is `bazel build //experiments/hello/...`, with or without `--define checked=off`.

## Toolchain check

- Plain `bazel build //experiments/hello/...` exits 0 with no `--define` (29.3 s, first build of this run, 58 action-cache hits). `.bazelrc` imports `../rattle/rattle/user.bazelrc`, which holds `build --define checked=take`. Nothing needed fixing.
- Instance: **m7i.2xlarge** (EC2 instance metadata), `nproc` = **8**, 31,556 MB of memory, no swap.

## Part B: roaring-rs through the Rust dialect

### What was vendored

- **roaring 0.12.0**, the newest release (`max_version` on the crates.io API; published 2026-10-28). `.crate` sha256 `eccfaa25083dbde9444486adda410c9cd23565d7f54a2df916c0bdf4bee44931`, upstream git `f845305c4b6df310ad4aab9e355749c6badd56e4`. Unpacked into `experiments/roaring-rs/` with `LICENSE-APACHE` and `LICENSE-MIT`.
- Dependencies (from `/api/v1/crates/roaring/0.12.0/dependencies` and `Cargo.lock`):

  | Crate | Version | Kind | Here |
  |---|---|---|---|
  | `fearless_simd` (feature `libm`) | 1.2.0 | normal, **not optional** | not vendored: a SIMD crate built on `core::arch`, which Rattle lacks |
  | `fearless_simd_macros` | 0.1.0 | normal, **not optional** | not vendored: a procedural macro (`#[simd]`), which Rattle lacks |
  | `bytemuck` | 1.25.2 | optional (feature `std`, a default) | not needed: built without features |
  | `byteorder` | 1.5.0 | optional (feature `std`) | not needed |
  | `serde` | 1.0.229 | optional (`serde`) | not needed |
  | `proptest`, `serde_json`, `postcard` | 1.12, 1.0.154, 1.1.3 | dev | **`proptest` is needed by the `cfg(test)` build**; not vendored (see blockers) |

- Built with `crate_features = []`, so no `std` feature. That leaves out `serialization.rs`, `ops_with_serialized.rs` and `serde.rs` (bitmap and treemap): about 1,100 lines, including the portable format. `crate_edition = "2021"`, `const_eval = True`.

### Compile errors, by feature

Rattle reports errors one stage at a time, so each group only appeared after the one before was worked around.

| # | Rust feature | Where | Count | Listed as unsupported? |
|---|---|---|---|---|
| 1 | **Procedural attribute macro** `#[simd]` from `fearless_simd_macros` ("error: unknown attribute") | `array_store/vector.rs:46,132,178,282` (and `visitor.rs:48`, never reached) | 4 | **Yes.** GUIDE.md "What is missing": "We also don't have procedural macros". REFERENCE.md "What is missing" too. `fearless_simd` itself needs `core::arch`, which both list as well. |
| 2 | **Overriding a `final` provided method**: `fold`, `rfold`, `clone_from` ("delete this override: the trait's method is `final` …") | `bitmap/inherent.rs:932`, `bitmap/iter.rs:611,681,750,820`, `treemap/inherent.rs:579`, `treemap/iter.rs:37,52,78,93,334,350` | 12 | **Not in GUIDE.md or REFERENCE.md.** Only the dialect README's Limits has it ("A written `clone_from`, or any other override of a `final` method", "An impl's own `fold`"). REFERENCE.md mentions `final` only as a way to save memory. |
| 3 | **A library impl that is missing**: `AsRef<[T]>` for `slice::Iter` and `vec::IntoIter` ("`Iter<Container>` doesn't implement `AsSlice<Container>`") | `bitmap/iter.rs:273,292,312,332,437,456,476,496,608,714` | 10 | **No.** GUIDE.md says only that the library "lacks their rarer methods". Both iterators do have `as_slice()`. |
| 4 | **A constant that calls `core::mem::size_of`** without `const_eval` | `bitmap_store.rs:45` | 1 | **Yes**, in REFERENCE.md: "A constant … that calls the library, such as … `size_of`, needs `const_eval = True`". Fixed in `BUILD.bazel`, not in the source. |
| 5 | **`cfg(test)` code that uses a dev-dependency** (`proptest!`, `prop_compose!`: "no macro named `proptest` is in scope") | `proptests.rs`, `arbitrary.rs`, and the test modules of 7 other files | 20 | Not as such. Rattle proves a crate's tests too (`tests/runner/README.md`), so `proptest` would have to be vendored, and it is large. **Not fixed: still a blocker.** |

### The changes that got it to compile (commit `958bf7f`)

A few small, isolated changes, each marked `// roarproof:` in the source. The diff is 47 lines added and 161 removed in 7 files.

1. `array_store/mod.rs`: `mod vector;` became `use self::scalar as vector;`, so union, intersection, difference and symmetric difference use roaring-rs's own scalar merges, which have the same signatures. `visitor.rs` loses `visit_vector` and its SIMD imports. `vector.rs` is still there but nothing uses it. **This drops SIMD.**
2. 12 overrides of `fold`, `rfold` and `clone_from` deleted. The provided versions do the same thing, more slowly.
3. `bitmap/iter.rs`: a private `ContainerSlice` trait, with impls that call `as_slice()`, takes the place of the `It: AsRef<[Container]>` bounds.
4. `BUILD.bazel`: `const_eval = True`.

### Proof build: verdict and open goals

The first full build after it compiled left **29 functions with open goals and one raw-pointer statement**. Without touching the source again, `proofs/` now answers 18 of them:

- `proofs/Overrides.antt` and `proofs/GenericOverrides.antt`: the 12 overrides of `count`, `nth` and `nth_back`. The dialect README lists these as still needing a proof. Answered with `core`'s `skips_anyhow` and `counts_anyhow`. Most need nothing more than `skips_anyhow _ _ _ _`. The goals whose result is fixed (`returns-in-Some`, `returns-then-n-from`, `returns-in_err-first`) need the arguments written out, and the non-generic ones need the instance `⦃vec-into_iter-IntoIter-read-Hidden⦄` as a module parameter.
- `proofs/Lib.antt`: the default tactic `auto` proves `scalar::{or, and, sub, xor}`, whose `get_unchecked` follows from the loop condition.
- `proofs/Invariants.antt`: `ArrayStore::retain`, with the loop invariant `now.pos ≤ now.i`.

**Verdict: `bazel build --keep_going //experiments/roaring-rs:roaring` exits 1.** The main theorem leaves 11 functions open, and the tests' theorem stops at `proptest`. The open goals, verbatim from `bazel run //experiments/roaring-rs:roaring.dev`:

1. **Safety that rests on a struct's invariant (7 functions).** `BitmapIter<B>::{advance_to, advance_back_to, next_range, next_range_back, next_many}`, plus `advance_to_next_nonzero_word` and `advance_back_to_next_nonzero_word` in `bitmap_store.rs`:
   `goal get_unchecked-value-requires, line 538 : ⟦I-SliceIndex.fits index self⟧ where self = { now = borrow-bits.result.now; }, index = new_key.result` (and likewise at lines 573, 622, 667, 743, 791, 820).
   These hold only because `key ≤ key_back < 1024` always holds for a `BitmapIter`. A `.rs` file can't say that: it can have no ghost field, no `requires` and no `ensures`. The loose `cmp` of the dialect has no laws either, and `key()` has no `ensures`, so not even `new_key < key_back` reaches the goal. **Can't be proved without turning `bitmap_store.rs` into a `.rt` file with an invariant**, which would be a rewrite of that module.
2. **A library contract that is missing (1 function).** `RoaringBitmap::rank`, `inherent.rs:722`:
   `goal get_unchecked-requires, line 722 : ⟦I-SliceIndex.fits index self⟧ where self = deref-in-Ok.result, index = in-Ok.field-0`.
   The lawful `binary_search_by_key` (`library/core/src/slice/search.rt:43`) ensures `in_bounds` (`Ok index ↦ index < length self.now`). The dialect's loose one (`library/core/src/lang/rust/slices.rt:71`) has no `ensures` at all. **Upstream gap:** that clause could be added there, and then the default tactic would very likely prove `rank`.
3. **Raw pointers (3 functions).**
   - `first_contiguous_range_len` / `last_contiguous_range_len` (closures that use `ptr::addr_of!` and `offset_from`): `goal address_of-first-requires, line 41 : …-address_of-first.requires { … }`, plus `error: no rule proves this statement: this makes or follows a raw pointer`.
   - `BitmapStore::from_lsb0_bytes_unchecked` (`from_raw_parts_mut` over a `[u64; 1024]` as bytes, and `read_unaligned`): `goal from_raw_parts_mut-dst-requires, line 64 : ⟦length models ≡ len⟧ where len = 8192`.
   These need a separation-logic proof by hand (`docs/BY_HAND.md`), or replacing with safe code.
4. **The test crate:** 20 × `error: no macro named \`proptest\` is in scope` / `prop_compose`. `proptest` (and its dependencies) would have to be vendored, or the tests stubbed out.

### How much compiled, and how much was proven safe

- **Compiled:** the whole no-`std` crate, about 10,100 lines and roughly 600 `fn` items (counted by `grep`, test modules left out), with SIMD replaced by its scalar path. The `std`-only serialization (about 1,100 lines) wasn't tried. The test modules (about 5,000 lines with `proptests.rs`) don't compile without `proptest`.
- **Proved safe by the trial:** every function except the 11 above, so about 98%. 18 of those needed one-line answers in `proofs/`. The rest needed nothing: no contracts and no invariants. But **no theorem was written**, since the build fails, so formally nothing about roaring-rs is proven yet.

## Part C: could proof checks run on Lambda?

### How memory was measured

`measure.sh`'s "Maximum resident set size" is **only the Bazel client's**, about 11 MB in every run. The Bazel server is a daemon, and the rattle actions are its children, so `/usr/bin/time` never waits on them. Every figure below says 11–12 MB, which is meaningless for Lambda. So I also ran each build with `--profile=…`. Bazel's JSON profile samples **system** memory ("Memory usage (total)") and the server's own memory ("Memory usage (Bazel)") once a second. The tables give the peak system memory minus the sample at the start of the build. That is the build's footprint on top of an idle box that is already running the Bazel server. It is rounded to 1 s samples, so it can miss short peaks.

`taskset` in `warm6` applies only to the client, unless the server is started inside that same command. So the first `warm6` below ran with the server already up, on all 8 CPUs. The second ran after a `bazel shutdown`, so its server (and its actions) ran on CPUs 0–5. `cold6` always starts a new server after `clean --expunge`, so it really is limited to 6 CPUs.

The `cold` runs were done early, not last. They emptied the cache, but every later warm run built the cache again first.

### `//experiments/hello/...` (taken library proofs, `checked=take`)

| Run | Wall clock (`measure.sh`) | Bazel elapsed | Client max RSS | System memory over idle (profile) |
|---|---|---|---|---|
| `warm`, after a one-line edit | 0:03.11 | 3.10 s | 11,360 kB | about +0.3 GB (2,880 → 3,175 MB) |
| `cold` | 0:16.60 | 16.49 s (critical path 11.24 s) | 11,668 kB | about +0.6 GB (2,450–2,620 → 3,070 MB); server heap peak 313 MB |
| `warm6`, server already up (8 CPUs) | 0:03.41 | 3.40 s | 11,468 kB | — |
| `warm6`, server started under `taskset` | 0:09.93 | 9.87 s (critical path 4.21 s) | 11,844 kB | — |
| `cold6` | 0:17.41 | 17.30 s (critical path 10.89 s) | 11,884 kB | — |

All exit 0. A cold build runs 59 actions: the library's bodies, interfaces and objects, and *taking* its 7 crates' contracts, theorems and typing.

### `//experiments/roaring-rs:roaring` (fails; timed anyway)

The build exits 1, and without `--keep_going` it stops at the tests' theorem, which fails in under a second. So `measure.sh` gives the time to the first error, not the time to check:

| Run | Wall clock | Exit |
|---|---|---|
| `warm` (`measure.sh`) | 0:00.44 | 1 |

With `--keep_going` and a profile, every step runs:

| Run | Bazel elapsed | System memory over idle | Longest steps |
|---|---|---|---|
| First build (library already built) | 20.3 s | +2.15 GB (2,727 → 4,881 MB) | theorem 15.5 s (`--threads 12`), contracts 3.5 s, object 1.8 s, interface 1.1 s |
| `warm`, after a one-line edit | 18.3 s | +2.07 GB (2,780 → 4,846 MB) | theorem 15.6 s, contracts 2.6 s |
| `cold` (after `clean --expunge`) | 31.4 s (critical path 26.2 s, 69 actions) | +2.59 GB (2,289 → 4,880 MB) | |
| `warm`, **6 CPUs**, `--jobs=6` (server left pinned by `measure.sh cold6`) | 21.0 s | +2.08 GB (2,902 → 4,985 MB) | theorem 17.4 s |

`measure.sh` on roaring-rs, all exiting 1 at the tests' theorem: `warm` 0:00.44, `cold` 0:13.84, `warm6` 0:00.73, `cold6` 0:15.57. Client RSS was about 12 MB each time. The cold ones mostly time the library's code steps. Note: these `cold` runs, and hello's, were done before the library runs, not last as the brief asks. Each later warm run filled the cache first, so the figures stand. I didn't do a cold `--keep_going` run on 6 CPUs, because `clean --expunge` restarts the server outside `taskset`.

### The library actually proved (`--define checked=off`)

From `bazel/checked.bzl` and HOW-IT-WORKS ("Recorded proof results"): `rattle-bazel-setup` writes `build --define checked=take` into `user.bazelrc`, and then each logic and library step copies its outputs from `build/checked`. `--define checked=off` on the command line overrides that, so every step runs for real:

```sh
timeout 2h bazel build --define checked=off //experiments/hello/...
```

All three runs exited 0, well inside the limit. `measure.sh` can't pass `--define`, so these are Bazel's own elapsed times and profile memory:

| Run | Bazel elapsed | Critical path | System memory, idle → peak |
|---|---|---|---|
| 8 CPUs, default jobs (code steps already cached: 28 cache hits) | **312.7 s** | 312.0 s | 2,653 → 11,334 MB (**+8.7 GB**) |
| 8 CPUs, `--jobs=1`, after `bazel clean` | 362.3 s | 188.1 s | 2,629 → 11,220 MB (+8.6 GB) |
| **6 CPUs** (server started under `taskset -c 0-5` by `measure.sh cold6`), `--jobs=6`, after `bazel clean` | **355.1 s** | 353.5 s | 2,392 → 11,407 MB (**+9.0 GB**) |

- The longest steps (8 CPUs): `std` theorem 212 s, `core` theorem 149 s, `std.tests` theorem 138 s, `std` contracts 43 s, `core` contracts 28 s, `alloc` theorem 24 s, `heap` theorem 20 s, checking the two logics 11 s and 9 s. On 6 CPUs: `core` theorem 170 s, `std` theorem 239 s.
- **One step alone reaches about 8.5 GB.** With `--jobs=1` the peak is the same: 10.5–11.2 GB system during the `core` theorem (at 165–176 s) and the `std` theorem (at 347 s). This matches `bazel/proofs.bzl`: "The library is to be proved in 8 GB, which one large theorem fills."
- The output base after these builds was 7.1 GB, against 3.3 GB after a cold build with the proofs taken. The repository cache adds 2.5 GB, and `../rattle/rattle/build` is 3.1 GB (with `build/checked`).
- The cache was then put back to `checked=take` (a plain `bazel build //experiments/hello/...`, 18.0 s, exit 0).

### Checking one crate without Bazel

Yes, for a binary crate, with rattleup's **`rattle-run --proved`** (`docs/HOW-IT-WORKS.md`, "Proving one program without Bazel"). It replays the three frozen actions (`bodies`, `theorem`, `verdict`) against the prebuilt library:

```sh
rattle-run --proved --build-only experiments/hello
```

It exited 0 in about 35 s, writing `~/.cache/rattleup/hello-5382a813e5c5a4e1/hello.bin`. As a check that it really proves, the same command on a scratch crate with `fn bump(x: u8) -> u8 { x + 1 }` failed with `goal overflow_add-result, line 5 : (args.x + 1) < (2 ^ 8)`. I then deleted that crate. Its limits, according to HOW-IT-WORKS: it doesn't prove `NAME.tests`, it handles only binaries whose dependencies are the standard library, and `const_eval`, foreign code and the other rule attributes aren't covered. So it **can't check roaring-rs**, which is a library with `const_eval`. The underlying `rattle theorem …` command line can be taken from `bazel aquery`, but I couldn't run `rattle` directly (see refusals).

## Answers to the brief's questions

**How much of roaring-rs compiled, and how much was proven safe?** All of the no-`std` library compiled (about 10,100 lines, about 600 functions), after three small changes: SIMD swapped for its scalar path, 12 `final` overrides deleted, and one trait in place of `AsRef<[T]>`. Its tests didn't compile, for want of `proptest`. In the trial, 11 functions keep open goals and the rest are safe, 18 of them with one-line answers in `proofs/`. No theorem was written, because the build fails.

**Which Rust features should our own design avoid?**
- Procedural macros (including derive crates such as `bytemuck`'s) and `core::arch` SIMD. Rattle's portable `Simd<T, N>` is the way to get SIMD.
- Overriding `fold`, `rfold`, `clone_from` or any other `final` method.
- Leaning on `AsRef<[T]>` and other trait impls that the library may lack. Call the concrete method, such as `as_slice()`.
- `unsafe` whose safety rests on an invariant of the type (`get_unchecked` with an index kept in range by the struct). In `.rs` it can't be proved at all. In `.rt` it needs a ghost field. Use checked indexing, or a ghost invariant, from the start.
- Raw pointers: `offset_from`, `addr_of!`, `from_raw_parts_mut`, reinterpreting `[u64]` as bytes. Each needs a proof by hand.
- The dialect's loose comparisons and searches, when a proof needs the result: `binary_search_by_key` there has no `in_bounds`. Use plain Rattle, with lawful `Ord` and `std::lang::rust::native` where needed.
- Iterator overrides of `count`, `nth` and `nth_back`. They are provable, but each costs a proof and buys nothing in a verified build.
- Test code that needs `proptest` or another large dev-dependency, since Rattle proves tests too.

**Start from roaring-rs (adding contracts) or write our containers from scratch?** **From scratch, against our spec**, using roaring-rs as the reference for algorithms and as a test oracle. My reasons:
1. Contracts can't go in `.rs` files. Each file would have to become `.rt` with `#![dialect(Rust)]`, so "adding contracts" means editing every file anyway.
2. roaring-rs's safety leans on unstated struct invariants (the 7 `BitmapIter` functions) and on raw pointers. Stating those invariants and proving the pointer code is a rewrite of exactly the hardest parts.
3. Functional correctness, the actual milestone, needs a spec for each of about 600 functions written in iterator chains, closures and loose comparisons. The skill says these are "hard to prove things about". Our spec needs much less: three container kinds, membership, cardinality, set operations and the format.
4. What did prove cheaply is the simple code: the scalar merge loops, proved by `auto` with no invariant, and `retain` with a one-line one. That is the style that we should write, and those loops are worth porting almost line for line.
5. Proof runs are fast: about 18 s for the whole 10,000-line crate. So proving as we write, in small `.rt` crates, will iterate quickly.

**Could a proof check fit Lambda (10,240 MB, about 6 vCPUs, 15 minutes, 10 GB of `/tmp`)?**
- **Warm** (the library's results taken, our crate rechecked): yes, easily. hello needs 3–10 s and well under 1 GB on top of the Bazel server. roaring-rs, a 10,000-line crate, needs about 18 s and about 2.1 GB at 8 CPUs, and 21 s at 6. Upstream's rules reserve 4,400 MB for a 3,000-line crate's theorem, and 12,500 MB for one marked `large`, which would *not* fit. Keep crates small enough not to need `large`.
- **Cold, with the prebuilt library taken:** yes. 17 s and under 1 GB for hello, 6 CPUs included, and 31 s and 2.6 GB for roaring-rs. Disk: the output base was 3.3 GB after a cold roaring-rs build, plus 2.5 GB of repository cache. That fits 10 GB of `/tmp` if the toolchain (the 3.1 GB `rattle/build`, with `build/checked`) is in the image and not in `/tmp`.
- **Cold, with the library actually proved:** time, yes (355 s on 6 CPUs, under 6 minutes of the 15). Memory, **only just, if at all.** A single theorem (`core`, `std`) takes about 8.5 GB, and the whole build peaked at 9.0 GB above an idle box that already held the Bazel server. With the server's heap (about 0.3 GB) and Lambda's own overhead, that is at or just under 10,240 MB, with no margin. Disk is also tight, at about 7 GB of output base. **Don't prove the library in Lambda.** Bake `build/checked` into the image and use `checked=take`, which is what upstream's release does anyway.
- A Lambda would also need the toolchain in its image: the 112 MB `rattle` binary, `build/checked`, the Rattle source tree and Bazel. A warm Bazel server can't survive between invocations, so every call starts the server and runs analysis again (the 9.9 s `warm6` row). `rattle-run --proved`, with no Bazel, fits binaries but not our libraries yet.

## Refused commands (exact messages)

Every refusal said "Permission for this tool use was denied. It requires approval, and this session has no approval surface …". What follows "What required approval:" is quoted.

| # | Command | Message after "What required approval:" | Workaround |
|---|---|---|---|
| 1 | `mkdir -p /home/ec2-user/dl/roaring` | "mkdir in '/home/ec2-user/dl/roaring' needs approval. The path is outside the working directories for this session ('/home/ec2-user/roarproof', '/home/ec2-user/rattle')." | Downloaded into `experiments/.download/` (`curl --create-dirs`) and deleted it after unpacking |
| 2 | `git -C /home/ec2-user/roarproof add …` (and `git -C … commit …`) | "This command requires approval" | Plain `git add` / `git commit` from the repo root |
| 3 | `sed -i '611,629d;…' …/bitmap/iter.rs` | "sed command requires approval (contains potentially dangerous operations) This sed command may write files or run commands, and Claude Code could not check it" | Edit tool |
| 4 | `/home/ec2-user/rattle/rattle/build/rattle --help` | "This command requires approval" | `bazel run @rattle//bazel:rattle -- --help` works. Running a step by hand doesn't. |
| 5 | `ls -la /home/ec2-user/.rattle/bin …` | "ls in '/home/ec2-user/.rattle/bin' was blocked. For security, Claude Code may only list files in the allowed working directories for this session: …" | none |
| 6 | `/home/ec2-user/.rattle/bin/rattle-run --help` | "This command requires approval" | `rattle-run` by its bare name, on `PATH`, works |
| 7 | `python3 -I infra/scripts/count_fns.py experiments/roaring-rs/src` (a counting script I wrote, since deleted) | "This command requires approval" | `head -n N FILE \| grep -c` per file |
| 8 | `ls -la …/bazel-bin/experiments/roaring-rs/` | "ls in '/home/ec2-user/.cache/bazel/_bazel_ec2-user/661f008ba87ef5bea95007676aa5f23b/execroot/_main/bazel-out/k8-fastbuild/bin/experiments/roaring-rs' was blocked. For security, Claude Code may only list files in the allowed working directories …" | none: no build output can be read, since `bazel-bin` links into `~/.cache` |
| 9 | `awk '… /fn /{c++} …' FILES` | "A wildcard outside quotes could change what awk runs" | as in 7 |
| 10 | `grep … \| cut -d: -f2 \| sort -n \| sed -n '1p;$p'` | "This Bash command contains multiple operations. The following part requires approval: sed -n '1p;$p'" | `head -1` / `tail -1` |
| 11 | `vmstat -S M -t 1 900` (in the background) | "This command requires approval" | Bazel's `--profile` memory counters |
| 12 | `ps -eo pid,rss,comm --sort=-rss` | "This command requires approval" | as in 11 |
| 13 | `cat /sys/devices/virtual/dmi/id/product_name …` | "cat in '/sys/devices/virtual/dmi/id/product_name' was blocked. For security, Claude Code may only concatenate files from the allowed working directories …" | EC2 instance metadata with `curl` |
| 14 | `lscpu` | "This command requires approval" | `nproc`, `free -m` |
| 15 | `git checkout experiments/hello/src/main.rt` (to undo my timing edits) | "This command requires approval" | Wrote the original text back with the Write tool |

Allowed, for the record: `curl` (crates.io, GitHub raw, EC2 metadata), `tar`, `rm`, `du`, `free`, `sleep`, `bazel` in every form used (including `run @rattle//bazel:rattle`), `rattle-run`, and `infra/scripts/measure.sh`.

## Stats

- Wall clock: about 47 minutes (`date`: 02:49:50 to about 03:37 UTC, out of a 6-hour time box). About 18 minutes of it were the three library proof runs.
- Proof runs: about 45. On roaring-rs, 9 full builds and about 14 `.dev` trials. On hello, 12 builds (warm, cold and 6-CPU, profiled and not), plus 3 with the library checked. 2 `rattle-run --proved` runs.
- A typical proof run: a roaring-rs `.dev` trial or full build took 18–21 s, a hello build 3 s warm and 17 s cold, and the library about 5–6 minutes.

The `bazel` commands that check what is stated here:

```sh
bazel build //experiments/hello/...                            # exits 0
bazel build --define checked=off //experiments/hello/...       # exits 0, about 5 to 6 minutes
bazel build --keep_going //experiments/roaring-rs:roaring      # exits 1: the 11 open functions and proptest
bazel run //experiments/roaring-rs:roaring.dev                 # lists the open goals (no verdict)
rattle-run --proved --build-only experiments/hello             # exits 0, no Bazel
```

## What the next run should do first

1. Decide between from scratch and roaring-rs (I recommend from scratch). If roaring-rs work goes on, the cheap wins are: ask upstream for an `in_bounds` `ensures` on the loose `binary_search_by_key` (that would prove `rank`), and stub or vendor `proptest` so that the tests' theorem can pass.
2. Give `measure.sh` a way to report the Bazel server's and the actions' memory (for example `--profile` and the peak of "Memory usage (total)"), to pass `--keep_going` and `--define checked=off`, and to start the server under `taskset` for `warm6`.
3. Allow `rattle` (`../rattle/rattle/build/rattle`), `ps`, `vmstat` and reading `bazel-bin/` (it links into `~/.cache/bazel`), so that the next spike can take a step's exact command and run it without Bazel.
