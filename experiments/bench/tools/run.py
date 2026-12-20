# SPDX-License-Identifier: Apache-2.0
"""Runs the benchmark harnesses directly from bazel-bin/, pinned to one core.

    python3 -I experiments/bench/tools/run.py OUT.txt [--cpu 2] [--impl NAME ...]
        [--workload NAME ...] [--input NAME ...] [--repeats R] [--slow-repeats R]

It pins itself with sched_setaffinity (as `taskset -c 2` would), so every
harness it starts runs on that core. Each harness prints RESULT lines; they are
appended to OUT.txt, with the command, and report.py makes the tables.
"""

import argparse
import os
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
BIN = os.path.join(ROOT, "bazel-bin", "experiments", "bench")
DATA = os.path.join(BIN, "data")

IMPLS = {
    "roarproof": os.path.join(BIN, "roarproof", "bench_roarproof"),
    "croaring-default": os.path.join(BIN, "bench_croaring_default"),
    "croaring-avx2": os.path.join(BIN, "bench_croaring_avx2"),
    "roaring-rs": os.path.join(BIN, "rust", "bench_roaring_rs"),
    "go": os.path.join(BIN, "go", "bench_go_", "bench_go"),
}

REAL = [
    "census-income", "census-income_srt", "census1881", "census1881_srt",
    "dimension_003", "dimension_008", "dimension_033", "uscensus2000",
    "weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes", "wikileaks-noquotes_srt",
]
SYNTH = ["sparse", "dense1", "runs"]


def plan(workloads, inputs):
    """(workload, args) pairs, in a fixed order."""
    out = []
    if "dense" in workloads and (not inputs or "synthetic" in inputs):
        out.append(("dense", ["dense", f"{DATA}/dense1.bin", f"{DATA}/dense2.bin"]))
    for w in ["successive", "write", "build"]:
        if w not in workloads:
            continue
        names = REAL if w == "successive" else SYNTH + REAL
        for n in names:
            if inputs and n not in inputs:
                continue
            out.append((w, [w, f"{DATA}/{n}.bin"]))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--cpu", type=int, default=2)
    ap.add_argument("--impl", action="append")
    ap.add_argument("--workload", action="append")
    ap.add_argument("--input", action="append")
    ap.add_argument("--repeats", type=int, default=7)
    a = ap.parse_args()
    os.sched_setaffinity(0, {a.cpu})
    impls = a.impl or list(IMPLS)
    workloads = a.workload or ["dense", "successive", "write", "build"]
    with open(a.out, "a") as log:
        log.write(f"# start {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())} cpu {a.cpu}\n")
        for workload, args in plan(workloads, a.input):
            for impl in impls:
                exe = IMPLS[impl]
                if not os.path.exists(exe):
                    print(f"skip {impl}: no {exe}", file=sys.stderr)
                    continue
                cmd = [exe] + args + [str(a.repeats)]
                log.write("# " + " ".join(os.path.relpath(c, ROOT) if c.startswith(ROOT) else c for c in cmd) + "\n")
                log.flush()
                t0 = time.time()
                p = subprocess.run(cmd, capture_output=True, text=True, env=dict(os.environ, BENCH_CPU="-1"))
                for line in p.stdout.splitlines():
                    if line.startswith("RESULT"):
                        log.write(line + "\n")
                if p.returncode != 0:
                    log.write(f"# FAILED {p.returncode}: {p.stderr.strip()[-500:]}\n")
                log.write(f"# took {time.time() - t0:.1f} s\n")
                log.flush()
                print(f"{impl} {' '.join(args[:1] + [os.path.basename(x) for x in args[1:]])}: "
                      f"{time.time() - t0:.1f} s, exit {p.returncode}", file=sys.stderr)
        log.write(f"# end {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n")


main()
