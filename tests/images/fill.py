# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Fills a mounted FAT volume through the kernel: names of each kind, files of sizes around the edges of sectors and
clusters, a directory of many entries, deep nesting, fragmented files and deleted entries.

    python3 fill.py MOUNT --seed N --scale S
"""

import os
import random
import sys


def main():
    root = sys.argv[1]
    seed = int(sys.argv[sys.argv.index("--seed") + 1])
    scale = int(sys.argv[sys.argv.index("--scale") + 1])
    if scale == 0:
        return
    rnd = random.Random(seed)

    def put(path, size):
        with open(os.path.join(root, path), "wb") as f:
            f.write(bytes(rnd.getrandbits(8) for _ in range(size)))

    for name in ["README.TXT", "MixedCase.Txt", "lower.txt", "Long file name with spaces.text", "a.b.c.d", "noext",
                 "\u65e5\u672c\u8a9e\u306e\u30d5\u30a1\u30a4\u30eb.txt", "\u00dcn\u00efc\u00f6d\u00e9 \u20ac.txt",
                 "emoji \U0001f600.txt", "x" * 200 + ".end", "trailing.dots.", "  spaces  "]:
        put(name.rstrip(". ") or "blank", rnd.randrange(0, 3000))
    for size in [0, 1, 511, 512, 513, 2047, 2048, 2049, 4095, 4096, 4097, 65539]:
        put("size-%d.bin" % size, size)
    put("big.bin", 300000 * scale)

    os.mkdir(os.path.join(root, "many"))
    for i in range(60 * scale):
        put("many/file-%05d.txt" % i, rnd.randrange(0, 700))

    path = "deep"
    for level in range(6 + scale):
        path = os.path.join(path, "level-%02d with a long name" % level)
        os.makedirs(os.path.join(root, path))
        put(os.path.join(path, "here.txt"), 100 + level)

    os.mkdir(os.path.join(root, "frag"))
    a = open(os.path.join(root, "frag", "one.bin"), "ab")
    b = open(os.path.join(root, "frag", "two.bin"), "ab")
    for _ in range(40 * scale):
        for f in (a, b):
            f.write(bytes(rnd.getrandbits(8) for _ in range(1000)))
            f.flush()
            os.fsync(f.fileno())
    a.close()
    b.close()

    os.mkdir(os.path.join(root, "holes"))
    for i in range(30):
        put("holes/entry number %d.txt" % i, 50)
    for i in range(0, 30, 3):
        os.remove(os.path.join(root, "holes", "entry number %d.txt" % i))
    put("holes/after.txt", 10)

    os.mkdir(os.path.join(root, "empty"))
    os.mkdir(os.path.join(root, "Dot.Dir.Name"))
    put("Dot.Dir.Name/inside.txt", 33)


main()
