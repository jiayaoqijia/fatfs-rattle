#!/bin/sh
# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# Every test of the README's quickstart, from the repository's root, after `bazel build //...`:
#
#     tests/run.sh FOLDER
#
# FOLDER gets the images and the answers. The two small images in tests/images/samples are always read. If mkfs.fat
# is there and sudo works without a password, tests/images/make.sh also makes images of each kind and fills them
# through Linux; otherwise that part is left out, and the last line says so. The Rust crate needs cargo.

set -eu
mkdir -p "$1"
out=$(cd "$1" && pwd)
here=$(pwd)
vt="$here/bazel-bin/tests/vector_test/vector_test"
left=0

for f in tests/images/samples/*.img.gz; do
    gunzip -c "$f" > "$out/$(basename "${f%.gz}")"
done
cp tests/images/samples/*.linux "$out/"
if command -v mkfs.fat > /dev/null && sudo -n true 2> /dev/null; then
    sh tests/images/make.sh "$out"
else
    left=$((left + 1))
fi

# The crate's answers, replayed here.
(cd tests/oracle && cargo run --release -q -- "$out" "$out/answers.txt")
"$vt" check "$out" "$out/answers.txt"

# What Linux sees in each image, against what this port lists.
for img in "$out"/*.img; do
    name=${img%.img}
    [ -f "$name.linux" ] || continue
    "$vt" list "$img" | sort > "$name.ours"
    sort "$name.linux" | diff - "$name.ours" > /dev/null || { echo "$(basename "$img"): differs from Linux"; exit 1; }
    echo "$(basename "$img"): $(wc -l < "$name.ours") lines, the same as Linux"
done

# Damaged copies of each image: every one must open or be refused, and every read must end.
"$vt" damage "$out" 40

# Random changes here and through Linux, and volumes that run full.
if [ "$left" -eq 0 ] && command -v fsck.fat > /dev/null; then
    tests/images/changes.sh bazel-bin/tests/write_test/write_test "$out/changes" 1
    tests/images/full.sh bazel-bin/tests/write_test/write_test "$out/full"
    # The same through a mount, if this machine lets us have one.
    if [ -c /dev/fuse ] && command -v git cpio > /dev/null; then tests/images/mounted.sh "$out/mounted" 1 < /dev/null; fi
fi

if [ "$left" -gt 0 ]; then
    echo "all passed; left out: the images of tests/images/make.sh (needs mkfs.fat and sudo)"
else
    echo "all passed"
fi
