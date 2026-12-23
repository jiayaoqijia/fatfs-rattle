# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `fatfs`

Copyright 2017 Rafał Harabień, under the [MIT](licenses/fatfs/LICENSE) license.

| Files | Follow |
|:--|:--|
| `fatfs/src/lib.rt` | `src/fs.rs`, `src/dir.rs` and `src/file.rs` of version 0.3.6: the names of the types and methods, and the errors they stand for |
| `fatfs/src/boot.rt`, `fatfs/specs/Boot.antt` | `src/boot_sector.rs`: the fields of the boot sector and the checks of its numbers |
| `fatfs/src/table.rt`, `fatfs/specs/Table.antt` | `src/table.rs`: the entries of FAT12, FAT16 and FAT32 |
| `fatfs/src/dir.rt`, `fatfs/specs/Entries.antt` | `src/dir_entry.rs` and `src/dir.rs`: a directory entry's bytes, long names and their checksum |

The definitions follow the layout of the format, which Microsoft's FAT specification describes, and decide the kind of
FAT as Linux decides it. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is
in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

## Needed to test

`tests/images/make.sh` and `tests/growth/run.sh` run `mkfs.fat` from dosfstools and mount the images with Linux's vfat
driver. The two images in `tests/images/samples` were made that way.
