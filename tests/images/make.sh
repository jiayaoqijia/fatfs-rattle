#!/bin/sh
# Copyright 2026 The fatfs-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# Makes FAT images with mkfs.fat and fills them through Linux: a loop mount, then files and directories written by
# the kernel's own vfat driver. Needs mkfs.fat, python3, and sudo for mount and umount. Run it as
#
#     tests/images/make.sh FOLDER
#
# FOLDER gets one image per kind (NAME.img) and, for each, what Linux sees in it (NAME.linux): a line per directory
# and file, in sorted order, as tests/images/list.py writes it.

set -eu
out=$(cd "$1" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
mnt="$out/mnt"
mkdir -p "$mnt"

fill() {
    # $1 is the image; the rest is passed to fill.py.
    img=$1
    shift
    sudo -n mount -o loop,uid=$(id -u),gid=$(id -g),utf8=1,shortname=mixed "$img" "$mnt"
    python3 "$here/fill.py" "$mnt" "$@"
    python3 "$here/list.py" "$mnt" > "${img%.img}.linux"
    sudo -n umount "$mnt"
}

make() {
    # $1 name, $2 FAT kind, $3 size in KiB, $4 sectors per cluster; the rest is passed to fill.py.
    name=$1 kind=$2 kib=$3 spc=$4
    shift 4
    rm -f "$out/$name.img"
    mkfs.fat -F "$kind" -s "$spc" -n FATFSTEST -C "$out/$name.img" "$kib" > /dev/null
    fill "$out/$name.img" "$@"
}

make fat12 12 1440 1 --seed 12 --scale 1
make fat16 16 32768 4 --seed 16 --scale 4
make fat32 32 131072 1 --seed 32 --scale 8
make fat32-4k 32 262144 8 --seed 33 --scale 16
make empty32 32 65536 1 --seed 0 --scale 0
