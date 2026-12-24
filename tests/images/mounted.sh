#!/bin/bash
# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# The same work on two mounts of the same volume, one served by mount/ and one by Linux's vfat driver: random scripts of
# changes, and tar, git, SQLite, and random reads and writes of one file. The answers, trees and bytes must be the same, and fsck.fat must find
# nothing in the volume that mount/ wrote.
#
#     tests/images/mounted.sh DIR ROUNDS      (as a user who can sudo; needs mkfs.fat and fsck.fat)

set -u
dir=$1; rounds=$2; here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
mkdir -p "$dir/a" "$dir/b"; dir=$(cd "$dir" && pwd); bad=0; n=0; ok=0; no=0
opts="uid=$(id -u),gid=$(id -g),utf8=1,shortname=mixed"
start() { rm -f "$dir/ours.img"; mkfs.fat -C -F "$1" -s "$2" "$dir/ours.img" "$3" > /dev/null && cp "$dir/ours.img" "$dir/linux.img" &&
    sudo mount -o "loop,$opts" "$dir/linux.img" "$dir/a" && sudo "$root/mount/fatfs-mount" "$dir/ours.img" "$dir/b"; }
stop() { # NAME: unmounts both, and compares what Linux reads from them
    sudo umount "$dir/a"; sudo umount "$dir/b"; while pgrep -f "mount $dir/ours.img" > /dev/null; do sleep 0.1; done
    fsck.fat -n "$dir/ours.img" > "$dir/fsck.txt" 2>&1 < /dev/null || { f=1; echo "$1: fsck.fat:"; head -12 "$dir/fsck.txt"; }
    sudo mount -o "loop,ro,$opts" "$dir/linux.img" "$dir/a"; sudo mount -o "loop,ro,$opts" "$dir/ours.img" "$dir/b"
    python3 "$here/list.py" "$dir/a" | sort > "$dir/a.txt"; python3 "$here/list.py" "$dir/b" | sort > "$dir/b.txt"
    sudo umount "$dir/a" "$dir/b"
    cmp -s "$dir/a.txt" "$dir/b.txt" || { f=1; echo "$1: other trees"; diff "$dir/a.txt" "$dir/b.txt" | cut -c1-160 | head -6; }
    [ $f = 0 ] || bad=$((bad + 1)); }
for ((r = 1; r <= rounds; r++)); do
  for k in "12 4 4096" "16 4 32768" "32 1 66000" "32 8 300000"; do
    n=$((n + 1)); f=0; start $k || exit 2
    python3 "$here/changes.py" make "$dir/script" --seed "$((r * 1000 + n))" --count 250 --most 40000
    python3 "$here/changes.py" run "$dir/script" "$dir/a" > "$dir/linux.txt"
    python3 "$here/changes.py" run "$dir/script" "$dir/b" > "$dir/ours.txt"
    ok=$((ok + $(grep -c '^ok$' "$dir/ours.txt"))); no=$((no + $(grep -c '^no$' "$dir/ours.txt")))
    cmp -s "$dir/linux.txt" "$dir/ours.txt" || { f=1; echo "FAT$k: other answers"; paste -d'|' "$dir/linux.txt" "$dir/ours.txt" "$dir/script" | awk -F'|' '$1!=$2' | cut -c1-160 | head -5; }
    python3 "$here/list.py" "$dir/b" | sort > "$dir/live.txt"
    stop "FAT$k, script $n"
    cmp -s "$dir/live.txt" "$dir/b.txt" || { echo "FAT$k, script $n: the mount showed another tree than the volume holds"; bad=$((bad + 1)); }
  done
done
echo "$n scripts on both mounts, $ok changes made and $no refused, $bad with a difference"

programs() ( # The folder to work in; what it prints must be the same on both.
    set -e; cd "$1"; export GIT_CONFIG_GLOBAL=/dev/null GIT_AUTHOR_DATE='2026-01-01T00:00:00Z' GIT_COMMITTER_DATE='2026-01-01T00:00:00Z'
    tar xf "$dir/work.tar"; find . | wc -l; tar cf - work --sort=name --mtime=@0 --owner=0 --group=0 --mode=644 | md5sum
    command -v git > /dev/null || echo "git is not there and was left out"
    if command -v git > /dev/null; then
        git init -q -b main repo; cd repo; git config core.fileMode false; git config user.name t; git config user.email t@example.com
        cp -r ../work/. .; git add -A; git commit -qm one; echo x >> "$(git ls-files | head -1)"; git commit -qam two
        git gc -q; git fsck --full 2>&1 | tail -1; git log --format=%T; cd ..
    fi
    python3 - <<'P'
import sqlite3
for mode in ("delete", "truncate"):
    c = sqlite3.connect("t.db"); c.execute("pragma journal_mode=" + mode)
    c.execute("create table if not exists t(a integer primary key, b text)")
    for k in range(20):
        c.executemany("insert into t(b) values (?)", [("%x" % (i * 7919 + k),) for i in range(1000)]); c.commit()
    c.execute("delete from t where a % 3 = 0"); c.commit(); c.execute("vacuum")
    print("sqlite", mode, c.execute("pragma integrity_check").fetchone()[0], c.execute("select count(*), sum(a), max(b) from t").fetchone()); c.close()
P
    python3 - <<'P'
import os, random
r = random.Random(7); m = bytearray()
with open("random.bin", "w+b") as f:
    for _ in range(4000):
        k = r.randrange(10); o = r.randrange(len(m) + 30000)
        if k < 6:
            d = r.randbytes(r.randrange(20000)); f.seek(o); f.write(d)
            if d:
                m.extend(bytes(max(0, o + len(d) - len(m)))); m[o:o + len(d)] = d
        elif k < 9:
            f.seek(o); n = r.randrange(50000); assert f.read(n) == bytes(m[o:o + n])
        else:
            f.truncate(o); m = m[:o] + bytes(max(0, o - len(m)))
        if len(m) > 3000000: f.truncate(1000); del m[1000:]
print("random", len(m))
P
    rm -rf work; sync )
mkdir -p "$dir/w/work"; (cd "$root" && find fatfs tests/images skills docs -type f | head -300 | cpio -pdm "$dir/w/work" 2> /dev/null); tar cf "$dir/work.tar" -C "$dir/w" work; rm -rf "$dir/w"
f=0; start 32 8 600000 || exit 2
for m in a b; do s=$(date +%s%N); programs "$dir/$m" > "$dir/p-$m.txt" 2>&1; echo "programs on $m: exit $?, $((($(date +%s%N) - s) / 1000000)) ms"; done
cmp -s "$dir/p-a.txt" "$dir/p-b.txt" && echo "programs: the same output" || { f=1; echo "programs: other output"; diff "$dir/p-a.txt" "$dir/p-b.txt" | head; }
rm -rf "$dir/a/repo/.git" "$dir/b/repo/.git"; stop programs
[ $bad = 0 ] && echo "all the same"
exit $((bad > 0))
