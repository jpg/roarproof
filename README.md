# roarproof

Formally verified Roaring bitmaps in [Rattle](https://github.com/anthropics/rattle).

> **Status:** private, early. Nothing here is proven yet. Rattle itself is an
> unmaintained research preview that only runs on x86-64 Linux; do not use this
> library in production.

## What we intend to prove

- **Set semantics.** Every operation (`add`, `remove`, `contains`, `and`, `or`,
  `andnot`, `xor`, cardinality, iteration) behaves exactly like the same
  operation on a mathematical set of 32-bit integers.
- **Container invariants.** Array containers stay sorted and hold at most 4,096
  values; bitset containers hold more than 4,096; run containers are sorted,
  non-overlapping and non-adjacent. Conversions between them preserve the set.
- **The portable format.** Serialization follows the
  [Roaring format spec](https://github.com/RoaringBitmap/RoaringFormatSpec),
  deserializing what we serialize gives back the same set, and validation
  rejects every malformed input, so a validated buffer can then be read with no
  further checks.

Goals, not results: speed comparable to CRoaring, checked with randomized tests
and benchmarks that use the portable format as common ground.

## Milestones

1. **Spike:** toolchain on the dev box, and roaring-rs through Rattle's Rust
   dialect (`docs/tasks/01-dialect-spike.md`).
2. **Spec:** the set model, container invariants and byte format, in `specs/`.
3. **Containers:** array, bitset, run, and the conversions between them.
4. **Bitmap operations** across every pair of container types.
5. **Portable format:** validation and round-trip proofs. Go public here.
6. **Speed:** SIMD and verified `asm fn` kernels, CRoaring comparisons, benchmarks.

## Layout

| Path | Contents |
|---|---|
| `specs/` | The specification, in AnTT |
| `docs/tasks/` | Briefs for agent runs, one per file |
| `docs/reports/` | What each run did, what is still open, and how long it took |
| `infra/` | The AWS dev box (a SAM/CloudFormation stack) and the agent runner |
| `CLAUDE.md` | Rules for agents working in this repo |

## Building

Rattle needs x86-64 Linux with AVX2 and at least 16 GiB of memory. This repo
expects an upstream Rattle checkout next to it, at `../rattle`, pinned to commit
`3237c1496bb7566637d2bacf51c67d8c984d4e56`. See `infra/README.md`.

## License

Apache-2.0, matching Rattle.
