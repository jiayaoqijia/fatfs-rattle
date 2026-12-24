# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Random changes of a volume, for tests/write_test and for Linux.

    python3 changes.py make SCRIPT --seed N --count N [--most BYTES]   writes a script
    python3 changes.py run SCRIPT MOUNT                                runs it on a mounted volume, an answer a line

The script's lines are those that tests/write_test reads. `run` answers "ok" or "no".
"""

import os
import random
import sys


def pattern(seed, n):
    out = bytearray()
    x = seed
    for _ in range(n):
        x = (x * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        out.append((x >> 33) & 255)
    return bytes(out)


def option(name, default):
    return int(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else default


NAMES = ["README.TXT", "readme2.txt", "Mixed.Case", "a", "b.c.d.e", "noext", "Long file name with spaces.text",
         "archive.tar.gz", "lower.toolong", "UPPER.TOO", "x+y=z;[1].txt", "\u65e5\u672c\u8a9e.txt", "\u00fcber stra\u00dfe.doc",
         "emoji \U0001f600 end", ".hidden", ".dotted.name", "thirteenchars", "fourteen chars", "PROGRA~1", "progra~1.txt",
         "n" * 255, "m" * 200 + ".end"]


def name(rnd):
    k = rnd.randrange(4)
    if k == 0:
        return rnd.choice(NAMES)
    if k == 1:
        return "same prefix %d.txt" % rnd.randrange(60)
    if k == 2:
        return "F%d.DAT" % rnd.randrange(40)
    return "".join(rnd.choice("abcXYZ 09._-") for _ in range(rnd.randrange(1, 40))).strip(" .") or "blank"


def make(path):
    rnd = random.Random(option("--seed", 1))
    most = option("--most", 20000)
    dirs, files, lines = [""], [], []

    def some(l):
        return rnd.choice(l) if l else "nothing/there"

    for i in range(option("--count", 200)):
        k = 0 if i < 5 else rnd.randrange(100)
        p = (some(dirs) + "/" + name(rnd)).lstrip("/")
        if k < 10:
            lines.append(["mkdir", p])
            dirs.append(p)
        elif k < 35:
            lines.append(["create", p])
            files.append(p)
            lines.append(["write", p, 0, rnd.randrange(1 << 30), rnd.choice([0, 1, 511, 512, 513, rnd.randrange(most)])])
        elif k < 60:
            lines.append(["write", some(files), rnd.choice([0, 1 << 30, rnd.randrange(most)]), rnd.randrange(1 << 30),
                          rnd.randrange(most)])
        elif k < 70:
            lines.append(["trunc", some(files), rnd.choice([0, 1, 512, rnd.randrange(most)])])
        elif k < 85:
            gone = some(files + files + dirs[1:])
            lines.append(["rm", gone])
            if gone in files and rnd.randrange(8):
                files.remove(gone)
        elif k < 97:
            old = some(files + dirs[1:])
            lines.append(["mv", old, p])
            for l in (files, dirs):
                if old in l and not p.startswith(old + "/"):
                    l[:] = [p + f[len(old):] if (f == old or f.startswith(old + "/")) and rnd.randrange(8) else f for f in l]
        else:
            lines.append(["flush"])
    lines.append(["flush"])
    with open(path, "w") as f:
        for l in lines:
            f.write(" ".join(w.encode().hex() if i > 0 and isinstance(w, str) else str(w) for i, w in enumerate(l)) + "\n")


def change(root, w):
    at = lambda h: os.path.join(root, bytes.fromhex(h).decode())
    if w[0] == "mkdir":
        os.mkdir(at(w[1]))
    elif w[0] == "create":
        os.close(os.open(at(w[1]), os.O_CREAT | os.O_EXCL | os.O_WRONLY))
    elif w[0] == "write":
        with open(at(w[1]), "r+b") as f:
            f.seek(min(int(w[2]), os.fstat(f.fileno()).st_size))
            f.write(pattern(int(w[3]), int(w[4])))
    elif w[0] == "trunc":
        with open(at(w[1]), "r+b") as f:
            f.truncate(min(int(w[2]), os.fstat(f.fileno()).st_size))
    elif w[0] == "rm":
        (os.rmdir if os.path.isdir(at(w[1])) else os.remove)(at(w[1]))
    elif w[0] == "mv":
        os.stat(at(w[1]))
        if os.path.exists(at(w[2])):
            raise OSError("exists")
        os.rename(at(w[1]), at(w[2]))
    else:
        os.sync()


def run(script, root):
    for line in open(script):
        try:
            change(root, line.split())
            print("ok")
        except OSError:
            print("no")


if sys.argv[1] == "make":
    make(sys.argv[2])
else:
    run(sys.argv[2], sys.argv[3])
