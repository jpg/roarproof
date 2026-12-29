#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""The tables of docs/bench/RESULTS.md and README.md, from round.sh's output.

    python3 -I experiments/bench/tools/results_tables.py ROUND_DIR [EXTRA_DIR]

Each figure is a build's lowest median over the rounds, as in `report --best`,
which computes the overall numbers from the same files. EXTRA_DIR has round.sh's
one round with other memory settings. One round has no lowest, so the last table
sets it beside each build's middle round.
"""

import collections
import glob
import math
import statistics
import sys

SYNTHETIC = ["sparse", "dense1", "runs"]
REAL = [
    "census-income", "census-income_srt", "census1881", "census1881_srt",
    "dimension_003", "dimension_008", "dimension_033", "uscensus2000",
    "weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes", "wikileaks-noquotes_srt",
]
INPUTS = SYNTHETIC + REAL
OPS = ["and", "and_count", "or", "xor", "andnot"]
LIBRARIES = {
    "CRoaring": ["croaring-avx2", "croaring-default", "croaring-avx2-v3", "croaring-default-v3"],
    "roaring-rs": ["roaring-rs", "roaring-rs-v3"],
    "Goaring": ["goaring", "goaring-v3"],
    "RoaringBitmap/roaring": ["go", "go-v3"],
}
BUILDS = ["roarproof"] + [b for builds in LIBRARIES.values() for b in builds]
# The build that counts for each library, and roarproof's.
COUNTED_BUILD = {"roarproof": "encode_sorted", "goaring": "AppendSorted", "goaring-v3": "AppendSorted"}

Row = collections.namedtuple("Row", "median per bytes allocs check")
rows = {}  # (build, workload, input, op) -> Row


def read(directory, keep=min):
    """Keeps, for each row, the round that has the lowest median, or the one that keep picks."""
    found = collections.defaultdict(list)
    for path in sorted(glob.glob(directory + "/*.txt")):
        for line in open(path, encoding="utf-8"):
            f = line.split()
            if not f or f[0] != "RESULT":
                continue
            key = (f[1], f[2], f[3], f[4])
            found[key].append(Row(statistics.median(map(float, f[10:])), float(f[5]), float(f[6]), f[7], f[8]))
    rows.update((key, keep(rounds, key=lambda r: r.median)) for key, rounds in found.items())


def middle(rounds, key):
    return sorted(rounds, key=key)[len(rounds) // 2]


def get(build, workload, name, op=None):
    """One row. Without an op: the workload's only one, or the one that counts."""
    if op is None:
        op = COUNTED_BUILD.get(build) if workload == "build" else None
    if op is not None:
        return rows.get((build, workload, name, op))
    found = [r for (b, w, i, _), r in rows.items() if (b, w, i) == (build, workload, name)]
    return found[0] if found else None


def geomean(values):
    values = list(values)
    return math.exp(sum(map(math.log, values)) / len(values))


def fmt(x):
    if x >= 1000:
        return f"{x:,.0f}"
    return f"{x:.0f}" if x >= 100 else f"{x:.1f}" if x >= 10 else f"{x:.2f}" if x >= 1 else f"{x:.3f}"


def table(head, body, bold=None):
    """Prints a table. bold(column) picks the best of a column's numbers."""
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    best = {}
    if bold:
        for c in range(1, len(head)):
            numbers = [r[c] for r in body if isinstance(r[c], float)]
            if numbers:
                best[c] = bold(numbers)
    for r in body:
        cells = []
        for c, v in enumerate(r):
            text = fmt(v) if isinstance(v, float) else v
            cells.append(f"**{text}**" if best.get(c) == v and isinstance(v, float) else text)
        print("| " + " | ".join(cells) + " |")
    print()


def fastest(library, workload, name, op=None):
    """The lowest median of a library's builds, and its row."""
    found = [r for r in (get(b, workload, name, op) for b in LIBRARIES[library]) if r]
    return min(found, key=lambda r: r.median) if found else None


def comparisons(workload):
    if workload == "dense":
        return [(workload, n, op) for n in ("synthetic", "hot") for op in OPS]
    if workload == "successive":
        return [(workload, n, op) for n in REAL for op in OPS]
    return [(workload, n, None) for n in INPUTS]


COUNTED = ["build", "load", "successive", "dense", "write"]


def speeds():
    print("## How many times as fast is roarproof?\n")
    body = []
    for w in COUNTED + ["all"]:
        cases = [c for x in COUNTED if w in (x, "all") for c in comparisons(x)]
        line = [f"{w} ({len(cases)})"]
        for lib in LIBRARIES:
            line.append(f"{geomean(fastest(lib, *c).median / get('roarproof', *c).median for c in cases):.2f}×")
        best = [min(fastest(lib, *c).median for lib in LIBRARIES) for c in cases]
        ours = [get("roarproof", *c).median for c in cases]
        line += [f"{geomean(o / b for o, b in zip(ours, best)):.2f}",
                 f"{sum(o < b for o, b in zip(ours, best))} of {len(cases)}"]
        body.append(line)
    table(["Workload"] + list(LIBRARIES) + ["roarproof ÷ the fastest", "roarproof wins"], body)

    print("## The same with each library against the best of all the others\n")
    body = []
    everyone = ["roarproof"] + list(LIBRARIES)
    cases = [c for x in COUNTED for c in comparisons(x)]
    time = lambda who, c: get("roarproof", *c).median if who == "roarproof" else fastest(who, *c).median
    for who in everyone:
        rivals = [min(time(o, c) for o in everyone if o != who) for c in cases]
        mine = [time(who, c) for c in cases]
        body.append([who, f"{geomean(m / r for m, r in zip(mine, rivals)):.2f}",
                     str(sum(m < r for m, r in zip(mine, rivals))),
                     f"{geomean(time(who, c) / time('roarproof', c) for c in cases):.2f}"])
    table(["Implementation", "÷ the best of the others", f"wins of {len(cases)}", "÷ roarproof"], body)


def dense():
    print("## 1. Dense, ns per pair of containers: 256 pairs, then one pair in the cache\n")
    for name in ("synthetic", "hot"):
        print(f"### {name}\n")
        body = [[b] + [get(b, "dense", name, op).median / get(b, "dense", name, op).per for op in OPS] for b in BUILDS]
        table(["Build"] + OPS, body, min)


def successive():
    print("## 1. Real data, successive operations: roarproof ÷ the fastest library\n")
    body = []
    for op in OPS + ["all 60"]:
        cases = [(n, o) for n in REAL for o in OPS if op in (o, "all 60")]
        ours = [get("roarproof", "successive", n, o).median for n, o in cases]
        usual = [min(fastest(lib, "successive", n, o).median for lib in LIBRARIES) for n, o in cases]
        either = []
        for (n, o), u in zip(cases, usual):
            places = [fastest(lib, "inplace", n, o) for lib in LIBRARIES]
            either.append(min([u] + [r.median for r in places if r]))
        line = [op]
        for best in (usual, either):
            line += [f"{geomean(o / b for o, b in zip(ours, best)):.2f}",
                     f"{sum(o < b for o, b in zip(ours, best))} of {len(cases)}"]
        for lib in LIBRARIES:
            line.append(f"{geomean(o / fastest(lib, 'successive', *c).median for o, c in zip(ours, cases)):.2f}")
        body.append(line)
    table(["Operation", "÷ fastest library", "faster on", "÷ fastest, in-place calls allowed", "faster on"]
          + [f"÷ {lib}" for lib in LIBRARIES], body)
    print("### By set: roarproof ÷ each library, over the five operations, and the fastest library\n")
    body = []
    for n in REAL:
        line = [n]
        for lib in LIBRARIES:
            line.append(f"{geomean(get('roarproof', 'successive', n, o).median / fastest(lib, 'successive', n, o).median for o in OPS):.2f}")
        best = [min((fastest(lib, "successive", n, o).median, lib) for lib in LIBRARIES) for o in OPS]
        line.append(", ".join(f"{o} {b[1]} {get('roarproof', 'successive', n, o).median / b[0]:.2f}" for o, b in zip(OPS, best)))
        body.append(line)
    table(["Set"] + list(LIBRARIES) + ["roarproof ÷ the fastest, by operation"], body)


def total(build, workload, names, op=None):
    found = [get(build, workload, n, op) for n in names]
    return None if None in found else (sum(r.median for r in found), sum(r.bytes for r in found), sum(r.per for r in found))


GROUPS = [["dense1"], ["sparse"], ["runs"], REAL]


def write():
    print("## 2. Writing, GB/s\n")
    body = []
    for b in BUILDS + ["memcpy"]:
        cells = [total(b, "write", g) for g in GROUPS]
        if None not in cells:
            body.append([b] + [size / t for t, size, _ in cells])
    table(["Build", "bitset-heavy", "array-heavy", "run-heavy", "real data"], body[:-1], max)
    print("memcpy:", ", ".join(fmt(x) for x in body[-1][1:]) if body[-1][0] == "memcpy" else "not measured", "\n")


def build():
    print("## 3. Building, ns per ID\n")
    ways = [("roarproof", o) for o in ("encode_sorted", "encode_sorted_checked", "from_slice+run_optimize+serialize")]
    ways += [("c-encoder", None)] + [(b, None) for b in BUILDS[1:]]
    ways += [(b, "FromSorted+MarshalBinary") for b in LIBRARIES["Goaring"]]
    body = []
    for b, op in ways:
        cells = [total(b, "build", g, op) for g in GROUPS]
        if None in cells:
            continue
        allocs = [get(b, "build", n, op).allocs for n in ("sparse", "dense1", "runs")]
        body.append([f"{b} {op or ''}".strip()] + [t / ids for t, _, ids in (cells[1], cells[0], cells[2], cells[3])]
                    + [" / ".join(allocs), " / ".join(f"{c[1]:,.0f}" for c in cells)])
    table(["Way", "sparse", "dense", "run-heavy", "real data", "allocations", "bytes: dense, sparse, runs, real"], body, min)


def load():
    for w, title in (("load", "Loading, copying"), ("open", "Opening in place")):
        print(f"## 4. {title}, µs per input\n")
        libs = [lib for lib in LIBRARIES if fastest(lib, w, "sparse")]
        body = []
        for n in INPUTS:
            times = {"roarproof": get("roarproof", w, n).median / 1000}
            times.update({lib: fastest(lib, w, n).median / 1000 for lib in libs})
            best = min(times.values())
            body.append([n] + [f"**{fmt(t)}**" if t == best else fmt(t) for t in times.values()])
        table(["Input", "roarproof"] + libs, body)
        for lib in libs:
            r = [get("roarproof", w, n).median / fastest(lib, w, n).median for n in INPUTS]
            print(f"roarproof ÷ {lib}: {geomean(r):.3f}, faster on {sum(x < 1 for x in r)} of {len(r)}")
        r = [get("roarproof", w, n).median / min(fastest(lib, w, n).median for lib in libs) for n in INPUTS]
        print(f"roarproof ÷ the fastest: {geomean(r):.3f}, faster on {sum(x < 1 for x in r)} of {len(r)}\n")
    print("## 4. Open many, use one, µs: load / open\n")
    libs = [lib for lib in LIBRARIES]
    body = []
    for n in REAL:
        times = {}
        for who in ["roarproof"] + libs:
            pick = (lambda op, who=who: get("roarproof", "use", n, op)) if who == "roarproof" else (
                lambda op, who=who: fastest(who, "use", n, op))
            times[who] = [r.median / 1000 if r else None for r in (pick("load_use"), pick("open_use"))]
        best = min(t for pair in times.values() for t in pair if t)
        body.append([n] + [" / ".join("—" if t is None else f"**{fmt(t)}**" if t == best else fmt(t) for t in pair)
                           for pair in times.values()])
    table(["Set", "roarproof"] + libs, body)


def memory_managers(directory, extra):
    print("## Memory managers: roarproof ÷ each library, all 115, each build's middle round\n")
    read(directory, middle)
    usual = dict(rows)
    cases = [c for x in COUNTED for c in comparisons(x)]
    ours = {c: get("roarproof", *c).median for c in cases}
    body, costs = [], []

    def line(name):
        best = [min(fastest(lib, *c).median for lib in LIBRARIES) for c in cases]
        body.append([name, f"{geomean(ours[c] / b for c, b in zip(cases, best)):.2f}"]
                    + [f"{geomean(ours[c] / fastest(lib, *c).median for c in cases):.2f}" for lib in LIBRARIES])

    line("the usual settings")
    census = {"CRoaring": [fastest("CRoaring", "successive", "census1881", op).median for op in ("or", "xor", "andnot")]}
    typical = {(b, c): get(b, *c).median for b in BUILDS[1:] for c in cases}
    for name, suffix, builds in (("glibc keeps the memory it frees", "", LIBRARIES["CRoaring"] + LIBRARIES["roaring-rs"]),
                                 ("Go's collector is on", "-gc", LIBRARIES["Goaring"] + LIBRARIES["RoaringBitmap/roaring"])):
        rows.clear()
        read(extra)
        changed = {(b, *key[1:]): rows[key] for b in builds for key in rows if key[0] == b + suffix}
        rows.clear()
        rows.update(usual)
        rows.update(changed)
        line(name)
        for b in builds:
            costs.append([b, name, f"{geomean(get(b, *c).median / typical[b, c] for c in cases):.2f}"])
        if not suffix:
            census["CRoaring, glibc keeps its memory"] = [fastest("CRoaring", "successive", "census1881", op).median for op in ("or", "xor", "andnot")]
    table(["Setting", "÷ the fastest"] + [f"÷ {lib}" for lib in LIBRARIES], body)
    table(["Build", "Setting", "its time ÷ its usual time"], costs)
    census["roarproof"] = [ours["successive", "census1881", op] for op in ("or", "xor", "andnot")]
    table(["census1881, µs per pass", "or", "xor", "andnot"],
          [[k] + [f"{t / 1000:.0f}" for t in v] for k, v in census.items()])


def main():
    read(sys.argv[1])
    for part in (speeds, dense, successive, write, build, load):
        part()
    if len(sys.argv) > 2:
        rows.clear()
        memory_managers(sys.argv[1], sys.argv[2])


main()
