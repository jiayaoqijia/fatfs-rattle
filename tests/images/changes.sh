#!/bin/bash
# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# Random scripts of changes, run here and by Linux on copies of the same volume: the same changes must go well, fsck.fat
# must find nothing in the volume written here, and Linux must read the same tree and bytes from both.
#
#     tests/images/changes.sh WRITE_TEST DIR ROUNDS      (needs mkfs.fat, fsck.fat, and sudo for the mounts)

set -u
bin=$1; dir=$2; rounds=$3; here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$dir/a" "$dir/b"; bad=0; n=0; ok=0; no=0
kinds=("fat12 1440 1 12" "fat12s4 4096 4 12" "fat16 32768 4 16" "fat16s1 16384 1 16" "fat32 66000 1 32" "fat32s8 300000 8 32")
opts="uid=$(id -u),gid=$(id -g),utf8=1,shortname=mixed"
for ((r = 1; r <= rounds; r++)); do
  for k in "${kinds[@]}"; do
    set -- $k; name=$1; kb=$2; s=$3; bits=$4; n=$((n + 1))
    rm -f "$dir/start.img"; mkfs.fat -C -F "$bits" -s "$s" "$dir/start.img" "$kb" > /dev/null || exit 2
    most=20000; [ "$name" = fat12 ] && most=6000
    python3 "$here/changes.py" make "$dir/script" --seed "$((r * 100 + n))" --count 250 --most "$most"
    cp "$dir/start.img" "$dir/linux.img"
    sudo mount -o "loop,$opts" "$dir/linux.img" "$dir/a" || exit 2
    python3 "$here/changes.py" run "$dir/script" "$dir/a" > "$dir/linux.txt"; sudo umount "$dir/a"
    "$bin" "$dir/start.img" "$dir/script" "$dir/ours.img" > "$dir/ours.txt" 2> "$dir/time" || { echo "$name round $r: ended early"; bad=$((bad + 1)); continue; }
    sed 's/^ok$/ok/; t; s/.*/no/' "$dir/ours.txt" > "$dir/ours-ok.txt"
    ok=$((ok + $(grep -c '^ok$' "$dir/ours.txt"))); no=$((no + $(grep -vc '^ok$' "$dir/ours.txt")))
    f=0
    cmp -s "$dir/linux.txt" "$dir/ours-ok.txt" || { f=1; echo "$name round $r: other answers"; paste -d'|' "$dir/linux.txt" "$dir/ours.txt" "$dir/script" | awk -F'|' '($1=="ok") != ($2=="ok")' | cut -c1-160 | head -5; }
    fsck.fat -n "$dir/ours.img" > "$dir/fsck.txt" 2>&1 || { f=1; echo "$name round $r: fsck.fat:"; head -12 "$dir/fsck.txt"; }
    sudo mount -o "loop,ro,$opts" "$dir/linux.img" "$dir/a" && sudo mount -o "loop,ro,$opts" "$dir/ours.img" "$dir/b" || exit 2
    python3 "$here/list.py" "$dir/a" | sort > "$dir/a.txt"; python3 "$here/list.py" "$dir/b" | sort > "$dir/b.txt"
    sudo umount "$dir/a" "$dir/b"
    cmp -s "$dir/a.txt" "$dir/b.txt" || { f=1; echo "$name round $r: other trees"; diff "$dir/a.txt" "$dir/b.txt" | cut -c1-160 | head -6; }
    if [ $f = 1 ]; then bad=$((bad + 1)); mkdir -p "$dir/bad"; cp "$dir/script" "$dir/bad/$name-$r.script"; cp "$dir/start.img" "$dir/bad/$name-$r.img"; fi
  done
done
echo "$n scripts, $ok changes made and $no refused, $bad scripts with a difference"
[ $bad = 0 ]
