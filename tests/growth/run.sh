#!/bin/sh
# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# Times each construct of the format at n, 2n and 4n copies of one small piece, in images that mkfs.fat makes and
# Linux fills: entries in one directory, long names, nesting, a long chain of small clusters, and a big file. Needs
# what tests/images/make.sh needs, and the benchmark built (`bazel build //bench`):
#
#     tests/growth/run.sh FOLDER
#
# The benchmark loads each image first, and times only the walk of the tree, the opening of a path, or the reads: the
# best of 7 rounds. Each line gives the construct, n, the microseconds for n, 2n and 4n, then the two ratios. A
# doubling should about double the time.

set -eu
out=$(cd "$1" && pwd)
here=$(cd "$(dirname "$0")/../.." && pwd)
bench="$here/bazel-bin/bench/bench"
mnt="$out/mnt"
mkdir -p "$mnt"

image() {
    # $1 file, $2 KiB, $3 sectors per cluster, $4 the Python that fills the mount at m.
    rm -f "$1"
    mkfs.fat -F 32 -s "$3" -C "$1" "$2" > /dev/null
    sudo -n mount -o loop,uid=$(id -u),gid=$(id -g),utf8=1 "$1" "$mnt"
    python3 -c "import os; m='$mnt'
$4"
    sudo -n umount "$mnt"
}

deep() {
    p=""
    i=0
    while [ $i -lt $1 ]; do p="${p}d/"; i=$((i + 1)); done
    echo "${p}end.txt"
}

for k in 1 2 4; do
    n=$((16000 * k))
    image "$out/entries-$k.img" 262144 1 "
for i in range($n): open(os.path.join(m, 'F%05d' % i), 'w').close()"
    n=$((800 * k))
    image "$out/names-$k.img" 262144 1 "
for i in range($n): open(os.path.join(m, ('%05d ' % i) + 'a long name ' * 19 + 'end'), 'w').close()"
    n=$((200 * k))
    image "$out/deep-$k.img" 262144 1 "
p = m
for i in range($n):
    p = os.path.join(p, 'd')
    os.mkdir(p)
open(os.path.join(p, 'end.txt'), 'w').write('deep')"
    n=$((16 * k))
    image "$out/chain-$k.img" 262144 1 "
open(os.path.join(m, 'chain.bin'), 'wb').write(os.urandom($n * 1048576))"
    n=$((60 * k))
    image "$out/big-$k.img" 524288 8 "
open(os.path.join(m, 'big.bin'), 'wb').write(os.urandom($n * 1048576))"
done

us() {
    # $1 the line's first word, then the benchmark's arguments.
    w=$1
    shift
    "$bench" "$@" | awk -v w="$w" '$1 == w { print $2 }'
}

row() {
    printf '%-12s %6s %10s %10s %10s  %5.2f %5.2f\n' "$1" "$2" "$3" "$4" "$5" \
        "$(echo "$4 / $3" | bc -l)" "$(echo "$5 / $4" | bc -l)"
}

row entries 16000 $(for k in 1 2 4; do us walk "$out/entries-$k.img"; done)
row long-names 800 $(for k in 1 2 4; do us walk "$out/names-$k.img"; done)
row nesting 200 $(for k in 1 2 4; do us open "$out/deep-$k.img" "$(deep $((200 * k)))"; done)
row chain-MiB 16 $(for k in 1 2 4; do us open "$out/chain-$k.img" chain.bin; done)
row big-MiB 60 $(for k in 1 2 4; do us open "$out/big-$k.img" big.bin; done)
