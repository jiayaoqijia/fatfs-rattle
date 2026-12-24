#!/bin/bash
# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# Volumes that run full, and root directories that do: what does not fit is refused, and fsck.fat must find nothing in
# what is left. Then how the time grows with twice and four times the work.
#
#     tests/images/full.sh WRITE_TEST DIR      (needs mkfs.fat and fsck.fat)

set -u
bin=$1; dir=$2; mkdir -p "$dir"; bad=0
hex() { printf %s "$1" | od -An -tx1 | tr -d ' \n'; }
check() { # NAME: the image that the script leaves
    "$bin" "$dir/f.img" "$dir/f.script" "$dir/f.out" > "$dir/f.txt" 2> "$dir/f.time" || { echo "$1: ended early"; bad=1; return; }
    fsck.fat -n "$dir/f.out" > "$dir/f.fsck" 2>&1 || { echo "$1: fsck.fat:"; head -8 "$dir/f.fsck"; bad=1; }
    echo "$1: $(sort "$dir/f.txt" | uniq -c | tr -s ' \n' ' ')"
}
for k in "12 1440 1" "16 16384 1" "32 34000 1"; do
    set -- $k; rm -f "$dir/f.img"; mkfs.fat -C -F "$1" -s "$3" "$dir/f.img" "$2" > /dev/null || exit 2
    { for i in $(seq 1 60); do echo "create $(hex "f$i")"; echo "write $(hex "f$i") 0 $i 700000"; done
      for i in $(seq 1 2 60); do echo "rm $(hex "f$i")"; done
      for i in $(seq 1 60); do echo "create $(hex "g$i")"; echo "write $(hex "g$i") 0 $i 300000"; done; echo flush; } > "$dir/f.script"
    check "FAT$1 full"
    { echo "mkdir $(hex d)"; for i in $(seq 1 700); do echo "create $(hex "a rather long name number $i")"; done; echo flush; } > "$dir/f.script"
    check "FAT$1, 700 names in the root"
done
rm -f "$dir/f.img"; mkfs.fat -C -F 32 -s 1 "$dir/f.img" 300000 > /dev/null || exit 2
for what in names file appends; do
    for n in 1 2 4; do
        { echo "mkdir $(hex d)"
          case $what in
          names) for i in $(seq 1 $((n * 250))); do echo "create $(hex "d/name number $i.text")"; done;;
          file) echo "create $(hex d/f)"; echo "write $(hex d/f) 0 7 $((n * 8000000))";;
          appends) echo "create $(hex d/f)"; for i in $(seq 1 $((n * 250))); do echo "write $(hex d/f) 1000000000 $i 20000"; done;;
          esac; echo flush; } > "$dir/f.script"
        "$bin" "$dir/f.img" "$dir/f.script" "$dir/f.out" > "$dir/f.txt" 2> "$dir/f.time"
        echo "time, $what x$n: $(cat "$dir/f.time"), refused $(grep -vc '^ok$' "$dir/f.txt")"
    done
done
exit $bad
