# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Lists what a mounted volume holds, a line per directory (`d PATH`) and file (`f PATH SIZE DIGEST`), in byte
order. The digest is FNV-1a of 64 bits, as tests/vector_test computes it.

    python3 list.py MOUNT
"""

import os
import sys


def fnv(data):
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def main():
    root = sys.argv[1]
    lines = []
    for here, dirs, files in os.walk(root):
        rel = os.path.relpath(here, root)
        rel = "" if rel == "." else "/" + rel
        for d in dirs:
            lines.append(("d %s/%s" % (rel, d)).encode())
        for f in files:
            with open(os.path.join(here, f), "rb") as h:
                data = h.read()
            lines.append(("f %s/%s %d %016x" % (rel, f, len(data), fnv(data))).encode())
    lines.sort()
    sys.stdout.buffer.write(b"".join(line + b"\n" for line in lines))


main()
