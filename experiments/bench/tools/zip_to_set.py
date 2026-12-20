# SPDX-License-Identifier: Apache-2.0
"""Turns one zip of real-roaring-datasets into a set file (see c/gen.c).

Each member of the zip is a text file of comma-separated IDs, one bitmap.
Members are taken in the order of their names, compared as numbers where they
hold one (so 9.txt comes before 10.txt), and each bitmap's IDs are sorted and
deduplicated, which the sets already are.

    python3 -I zip_to_set.py IN.zip OUT.bin
"""

import re
import struct
import sys
import zipfile


def order(name):
    digits = re.findall(r"\d+", name)
    return (int(digits[-1]) if digits else -1, name)


def main():
    src, dst = sys.argv[1], sys.argv[2]
    with zipfile.ZipFile(src) as z:
        names = sorted((n for n in z.namelist() if not n.endswith("/")), key=order)
        bitmaps = []
        for n in names:
            text = z.read(n).decode("ascii")
            ids = sorted({int(t) for t in re.split(r"[,\s]+", text) if t})
            bitmaps.append(ids)
    with open(dst, "wb") as out:
        out.write(struct.pack("<I", len(bitmaps)))
        for ids in bitmaps:
            out.write(struct.pack("<I", len(ids)))
            out.write(struct.pack("<%dI" % len(ids), *ids))


main()
