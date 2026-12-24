<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fatfs-rattle</h1>

<p align="center">
  <strong>FAT12, FAT16 and FAT32 volumes with long names, read and written, with proofs.</strong>
  <br />
  The Rust crate <a href="https://github.com/rafalh/rust-fatfs"><code>fatfs</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20Linux-13%2C362%20changes-blue" alt="tested against Linux: 13,362 changes" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20fatfs%200.3.6-12%2C744%20answers-blue" alt="tested against fatfs 0.3.6: 12,744 answers" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rafalh/rust-fatfs"><img src="https://img.shields.io/badge/port%20of-fatfs-dea584?logo=rust&amp;logoColor=white" alt="port of: fatfs" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved, reading:** `FileSystem::new`, `iter`, `open_dir`, `open_file`, `read` and `stats` each give exactly what a
> definition over the device's bytes gives, for any bytes at all, damaged or not.
> **Proved, writing:** after `write_all` and `save`, the file reads as the bytes it had with the written ones over them
> or after them, if its chain is whole and it shares no cluster with its directory, as on every good volume.
> `create_file`, `create_dir`, `remove`, `rename`, `truncate` and `save` change the directory's list of entries by
> exactly the one entry they should. A cluster is only taken if it was free. Every cluster in use that belongs neither
> to the file nor to its directories keeps its data and its place in its chain. If the device fails in the middle of
> `write_all` or `save`, that data is still safe.
> **Proved for all functions:** on any bytes they end with an error or an answer, never a panic, a read or write outside
> the device or an endless loop. With a `FileDevice`, that holds as long as the operating system's own calls return.
> **Only tested:** that the definition reads and writes a volume as Linux does; that a change is made when it should be,
> since the contracts allow a refusal; and that a whole good volume stays good. In 72 random scripts, 13,362 changes made
> here and by Linux's own vfat driver gave the same trees and bytes, and `fsck.fat` found nothing in any volume written
> here.
> **Missing:** any promise about a crash, since FAT has no journal; time stamps (every entry gets January 1, 1980), the
> volume label, `format_volume`, partition tables and exFAT; and a device other than memory, though the trait `Device` is
> public. **Differs:** names are compared ignoring the case of ASCII letters only, so `rename` can't change just the case
> of a name; `rename` never replaces a file; a file's new size is in its directory only after `save`; empty parts of a
> path are passed over, and `.` and `..` are not steps of a path; `seek` stops at the size; and the kind of FAT is
> decided as Linux decides it, so a FAT32 with few clusters opens.
> **Mounting:** [`mount`](mount) serves a volume to Linux through FUSE, so that any program can use it. Proved for it: on any
> request it ends with an answer and never panics, and it calls the proved functions only as their contracts ask. Not
> proved: that its answers are what a file system should give, which is tested against Linux's own driver.
> **Limits:** a whole image is held in memory, also of a disk that is mounted. Each change of a directory reads all of it, so making n files in one
> directory takes time in proportion to n². See [Tests](#tests).

## Features

- Reads FAT12, FAT16 and FAT32, with long names in UTF-16 given as UTF-8, and short names with their case flags.
- Lists directories, opens files and directories by path from any directory, reads and seeks, and counts free
  clusters.
- Makes, writes, truncates, renames and removes files and directories, with long names and the short names that go with
  them, in every copy of the table that the volume keeps.
- Every function has a contract over the device's bytes, in terms of the definition in [`fatfs/specs`](fatfs/specs),
  and ends on any bytes: a stick from a stranger can't make it panic, leave the image or loop.
- A change of a directory is made in memory first and read back with the proved reader. Only if exactly the right entry
  changed is it written.
- A file keeps its place in its chain, so reading it through costs time in proportion to its size.
- A volume in a file or on a disk can be [mounted](#mount-it) and used by any program: `git`, `tar` and SQLite work on it.
- The device is a trait with a ghost history of its writes and syncs.
- No `unsafe`, no axioms, no dependencies but Rattle's standard library.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) for the crate that this one is compared
with, and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no
binary release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has
to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests and the benchmark:

```bash
git clone https://github.com/jiayaoqijia/fatfs-rattle.git
cd fatfs-rattle
bazel build //...
bazel run //example

# Images read here, through Linux, and with the Rust crate; damaged copies; random changes made here and by Linux
tests/run.sh build/test

# The benchmark, here and with the Rust crate, on one of the images
bazel run //bench -- $PWD/build/test/fat32.img
(cd bench/rust && cargo run --release -- ../../build/test/fat32.img)
```

`tests/run.sh` always reads the two small images in [`tests/images/samples`](tests/images/samples). If `mkfs.fat` is
there and `sudo` works without a password, it also makes an image of each kind and fills it through a loop mount; its
last line says if it left that out. The benchmark needs those images: give it `build/test/fat12.img` otherwise.

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8 cores.
This library's own proofs take a few minutes more.

### Mount it

```bash
mkfs.fat -C stick.img 100000 && mkdir -p folder
sudo mount/fatfs-mount stick.img folder        # or a partition, such as /dev/sdb1, that nothing else has mounted
cp README.md folder/ && ls -l folder
sudo umount folder                             # ends the server and makes everything durable
```

Try it with a copy first: this is research code, and it writes to the disk that you give it.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "fatfs_rattle")
local_path_override(module_name = "fatfs_rattle", path = "../fatfs-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@fatfs_rattle//fatfs",
    ],
)
```

Then read an image:

```rattle
use fatfs::{FileSystem, MemDevice};

let fs = FileSystem::new(MemDevice::from_bytes(image))?;
let mut f = fs.open_file(&fs.root_dir(), b"docs/notes.txt")?;
loop {
    let part = fs.read(&mut f, 65536)?;
    if part.is_empty() {
        break;
    }
    // use the bytes
}
```

and change it:

```rattle
let mut fs = FileSystem::new(MemDevice::from_bytes(image))?;
let root = fs.root_dir();
fs.create_dir(&root, b"Logs")?;
let mut h = fs.create_file(&root, b"Logs/Long name of today.txt")?;
fs.write_all(&mut h, b"started\n")?;
fs.save(&mut h)?;                        // the size goes to the directory
fs.rename(&root, b"notes.txt", &root, b"Logs/notes.txt")?;
fs.flush()?;                             // FAT32's count of free clusters, and a sync
let image = fs.device().contents();
```

## Formal verification

Rattle checks a proof for each program that it builds. Each public function has a contract in
[`fatfs/src/lib.rt`](fatfs/src/lib.rt), and the contracts name the definitions in [`fatfs/specs`](fatfs/specs):

| Definition | What it says |
|:--|:--|
| [`Boot.antt`](fatfs/specs/Boot.antt) | Which boot sectors describe a volume, checked in the order the code checks them, and the numbers they give: sizes, where the table, the root and the data start, the kind of FAT |
| [`Table.antt`](fatfs/specs/Table.antt) | The table as a map from each cluster to the next one, free, bad or the end, and the chain from a cluster |
| [`Entries.antt`](fatfs/specs/Entries.antt) | The entries of a directory's bytes: short names, long names joined to their short entry by its checksum, attributes, first cluster and size |
| [`Read.antt`](fatfs/specs/Read.antt) | What each reading function gives: the entries of a directory, a step along a path, the bytes of a file at a position, the free clusters |
| [`Tree.antt`](fatfs/specs/Tree.antt) | Everything on a volume as a tree of paths with the bytes of each file, and what makes a volume good |
| [`Write.antt`](fatfs/specs/Write.antt) | What a write leaves: bytes over bytes, an entry of the table in each copy, a file's clusters and bytes, a directory's bytes |
| [`Edit.antt`](fatfs/specs/Edit.antt) | What each change by path does to the entries of the directories, step by step |

### What is proved

**Each reading function is an equation with its definition, for any bytes.** If the device's bytes are `bs` and the boot sector
gives the numbers `g`, then `iter` gives `entries_at bs g d`, `open_dir` and `open_file` give `open_dir` and `open_at`
of the path, `read` gives `read_file bs g first size pos n`, and `stats` gives `free bs g`. A device that may fail can
also give `Error::Io` instead; a `MemDevice` never fails. `FileSystem::new` gives an error exactly when `volume bs` of
[`Boot.antt`](fatfs/specs/Boot.antt) does, the same error, and a volume that opens is sane: its numbers are within
limits, and its regions lie in order within the device.

**No promise rests on the volume being good.** Real sticks often have clusters that no file holds, or two names in a
directory that differ only in case. The contracts hold for those as for any bytes. `Good` in
[`Tree.antt`](fatfs/specs/Tree.antt) says what a good volume is: every chain ends where its size says, no two share a
cluster, every cluster in use is in a chain, and no two names in a directory clash. The code reads the active copy of the
table, and writes every copy that the volume keeps up to date.

**The tree is what the functions read.** The theorems in [`fatfs/specs/Lemmas`](fatfs/specs/Lemmas) join the
definition of the tree to the functions: `iter-of-entry` and `iter-of-root` say that `iter` gives the entries of the
bytes that the tree reads for a directory, and `read-in-tree` that on a volume that opens, a `read` at any position of a
file whose bytes the tree reads as `c` gives the bytes of `c` there. The [example](example/src/head.rt) proves its own
contract with `read-in-tree`.

**What was written is what is read.** `write-then-read` in [`Steps.antt`](fatfs/specs/Lemmas/Steps.antt) joins
`write_all` and `save` to the reader: the bytes that the tree reads for the file's entry are the old ones with the
written ones over them or after them. It asks that the file's chain ends, that it is long enough for the file's size,
and that the file and its directory share no cluster.

**A change touches only what it should.** `write_all` says of every cluster outside the file that its entry in the table
and its data are as before, and that the clusters the file gained were free. The changes of a directory say the same
of every cluster in use that isn't the directory's, and give the new list of entries: the old one with one entry
added, dropped or resized. `removed-whole` puts the steps of `remove` together: the entry is gone, its clusters are free,
and all other clusters in use have the entry and the data that they had.

For the other changes, `created-others`, `made-dir-others`, `cut-others` and `renamed-others` say what every other cluster
in use keeps.

**If the device fails, others are safe.** Whatever a failed `write_all` or `save` leaves in the bytes it was to write, the
data of every cluster in use that isn't the file's or the directory's is as before. The table may be left changed in
part.

**The mount can't be made to crash.** Every function of [`mount/src`](mount/src) but the main loop is total: whatever bytes
come as a request, it answers or says why not. The server keeps the file it is at open between requests, with the
invariant that it can be read and written on the volume as it is. What the kernel's protocol means isn't defined here,
so that an answer is the right one is tested, not proved.

**Reading costs a step per cluster.** A `File` keeps the cluster it is at, and `read`'s contract keeps the invariant
that this is the chain's cluster at that index. Reading on goes one step along the chain; only a seek backwards starts
from the first cluster again. `iter` reads a directory's chain once and its bytes once.

**Any bytes are safe.** Every function is total: it ends, and never panics or reads outside the device, on every image
and path. Each chain is followed for at most as many steps as the volume has clusters, so a ring in the table gives
`Error::Loop` for a directory, and a file stops at its size.

### What is not proved

| Question | What there is instead |
|:--|:--|
| Does the definition read a volume as Linux does? | It follows the layout of the format, and the tests compare with Linux and with the crate |
| Does a walk with `iter` and `open_dir` over the whole volume give exactly `tree`? | Each step is proved; the tests walk whole volumes |
| Does a whole good volume stay good, and does every other path keep its place in `tree`? | Each change says what it leaves of every cluster; the tests compare whole trees with Linux, and run `fsck.fat` |
| Is a change made whenever it could be? | A contract allows an error. The random scripts are refused here exactly when Linux refuses them |
| What does a crash leave? | Nothing is promised. The order of writes puts data before the table and the table before the directory |
| Is it fast? | [Benchmarks](#benchmarks) and timings of n, 2n and 4n; nothing is proved |

[SOUNDNESS.md](SOUNDNESS.md) says what the proofs rest on, and why there is no clause about crashes.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Specification | Proofs |
|--:|--:|--:|--:|
| 2,660 | 586 | 824 | 6,037 |

The definition came first, as a function from the device's bytes to a tree of names and contents, and each function's
contract is then one equation with a part of it. The hardest part to state was a ring in the table: a chain is followed
with fuel of as many steps as the volume has clusters, so every definition ends, and the code follows the same count.

The theorem that a read gives the tree's bytes needed the most lemmas: that the clusters of a file's chain are the ones
that `along` reaches from its start, that each lies within the device and is a whole cluster long, and so that the bytes
at a position are those of the cluster at that position divided by the cluster's size.

For writing, the longest proofs are about chains: that a chain has no cluster twice and so never outgrows the volume,
that it grows by one free cluster at its end, and that all other chains stay. Entries of FAT12 share bytes with their
neighbours, which took a case of its own. For directories the proof is short, because the code checks each change
with the reader that was already proved, instead of a proof about how long names are encoded.

## Design

**A volume.** The boot sector gives the size of a sector and of a cluster, where the table, the root and the data
start, and how many clusters there are. The kind of FAT follows as Linux has it: FAT32 if the 16-bit count of sectors
per table is 0, else FAT12 for fewer than 4,085 clusters and FAT16 for more.

```mermaid
flowchart LR
    b["boot sector"] --> t["table:<br/>cluster → next, free, bad or end"]
    b --> r["root: a region<br/>(FAT12, FAT16)<br/>or a chain (FAT32)"]
    r --> e["entries:<br/>long names, short name,<br/>attributes, first cluster, size"]
    e --> d["a directory:<br/>its chain's bytes"]
    e --> f["a file:<br/>the first size bytes<br/>of its chain"]
    d --> e
    t -.-> d
    t -.-> f
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class t,r,e step
```

**Paths.** A path is split at `/`, and its empty parts are passed over. Each part names the first entry in the
directory whose long or short name it is, ignoring the case of ASCII letters, and `.` and `..` are passed over as
names: a path only goes down.

**Files.** A file is its first cluster, its size, its position, and the cluster it is at. `read` gives the bytes from
the position to the end of the file, of the room asked for or of the cluster, whichever comes first, and moves on.

**Changes.** A change of a directory reads the directory, makes the new bytes in memory, reads the entries of both and
compares them. If exactly the right entry was added, dropped or changed, the changed part is written. New data and new
clusters are written before the entry that names them, and an entry goes before its clusters are freed.

```mermaid
flowchart LR
    a["bytes of the directory"] --> n["new bytes,<br/>in memory"]
    a --> e1["entries before"]
    n --> e2["entries after,<br/>by the proved reader"]
    e1 --> c{"only the<br/>right entry<br/>changed?"}
    e2 --> c
    c -->|yes| w["write"]
    c -->|no| x["error,<br/>nothing written"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class w good
    class x bad
```

**The mount.** [`mount/fatfs-mount`](mount/fatfs-mount) opens `/dev/fuse`, mounts it, and gives it to the server as its
standard input. Each request is one read, and each answer one write.

```mermaid
flowchart LR
    p["any program"] --> k["Linux kernel"]
    k -->|"request"| s["mount: the server"]
    s -->|"answer"| k
    s --> f["fatfs: the proved<br/>file system"]
    f --> c["copy in memory"]
    f --> d["image or disk"]
    classDef proved fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class f proved
```

A file that is removed while it is open gets a hidden name, `.fuse_hidden…`, and goes when the last program closes it. A
rename over an existing file removes that one first, so a crash between the two leaves only the new file, under its old
name. Owner, mode and
times can't be changed. Renaming a file to the same name in another case does nothing, because the kernel takes the two
for one.

## API

| Rust crate | Here |
|:--|:--|
| `FileSystem::new(disk, FsOptions::new())` | `FileSystem::new(MemDevice::from_bytes(bytes))` |
| `fs.root_dir()` | The same, a `Dir` |
| `dir.iter()` | `fs.iter(&dir)`, a `Vec<Entry>` |
| `dir.open_dir(path)`, `dir.open_file(path)` | `fs.open_dir(&dir, path)`, `fs.open_file(&dir, path)` |
| `entry.file_name()`, `short_file_name()`, `is_dir()`, `attributes()`, `len()`, `to_dir()`, `to_file()` | `name()`, `short_name()` (as UTF-8 bytes), `is_dir()`, `attributes()`, `len()`, `to_dir()`, `to_file()` |
| `file.read(&mut buf)` | `fs.read(&mut file, n)`, a `Vec<u8>` |
| `file.seek(SeekFrom::Start(pos))` | `file.seek(pos)` |
| `fs.stats()?.free_clusters()` | `fs.stats()` |
| `dir.create_file(path)`, `dir.create_dir(path)` | `fs.create_file(&dir, path)`, `fs.create_dir(&dir, path)`. An existing file isn't opened: `Exists` |
| `file.write_all(&buf)`, then `flush` or drop | `fs.write_all(&mut h, &buf)`, then `fs.save(&mut h)`, with an `h` from `create_file` or `open_rw` |
| `file.truncate()` | `fs.truncate(&mut h)`, at the position |
| `dir.remove(path)`, `dir.rename(from, &dir2, to)` | `fs.remove(&dir, path)`, `fs.rename(&dir, from, &dir2, to)` |
| `fs.unmount()` | `fs.flush()` |
| `io::Error` | `fatfs::Error`: `Io`, `Boot`, `Chain`, `Short`, `Loop`, `NotFound`, `IsDir`, `NotDir`, `Full`, `RootFull`, `Name`, `Exists`, `NotEmpty`, `IntoItself`, `TooBig`, `SmallTable` |

### What is missing

- `format_volume`, time stamps and the volume label. New entries are dated January 1, 1980.
- A `rename` that replaces a file, or that changes only the case of a name.
- A device that reads from the disk as it goes: `FileDevice` holds a copy of the whole volume in memory.
- Partition tables: an image must start with its boot sector. exFAT.
- `SeekFrom::End` and `SeekFrom::Current`, and code pages other than the one the definition reads short names with.

## Use it with an AI model

[`skills/fatfs-rattle`](skills/fatfs-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
gives and what a proof can use. In Claude Code, install it as a plugin:

```
/plugin marketplace add jiayaoqijia/fatfs-rattle
/plugin install fatfs-rattle@fatfs-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/fatfs-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> List every file on this SD card image with its size, and prove that it never panics on an image that someone else
> made.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`fatfs/src`](fatfs/src) | The code, with its contracts |
| [`fatfs/specs`](fatfs/specs) | The definition, and [lemmas](fatfs/specs/Lemmas) for callers |
| [`fatfs/proofs`](fatfs/proofs) | The proofs |
| [`mount`](mount) | The server that lets Linux mount a volume |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/images`](tests/images) | Images made by `mkfs.fat` and filled by Linux, and two small ones to start from |
| [`tests/oracle`](tests/oracle) | A Rust program that writes the crate's answers on those images |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, lists images and reads damaged ones |
| [`tests/write_test`](tests/write_test) | The proved program that runs scripts of changes on an image |
| [`tests/growth`](tests/growth) | Timings of n, 2n and 4n for each construct |
| [`bench`](bench) | The benchmark, here and in Rust |

## Tests

[`tests/images/make.sh`](tests/images/make.sh) makes an image of each kind with `mkfs.fat` and fills it through Linux:
a loop mount, and files and directories written by the kernel's vfat driver. Names of every kind go in: short ones,
mixed and lower case, long ones up to 204 characters, Japanese, accents and an emoji, and names with several dots.
Files of every size around a sector's and a cluster's, two files written in turn so that their chains are fragmented, a
directory of up to 960 entries, nesting up to 22 deep, and a directory with deleted entries.

| Image | Made with | Compared |
|:--|:--|:--|
| FAT12, 1.44 MB | `mkfs.fat -F 12` | Each path, size and file's digest, as Linux lists them: 129 lines, the same |
| FAT16, 32 MB, 2 KB clusters | `mkfs.fat -F 16 -s 4` | 315 lines, the same |
| FAT32, 128 MB, 512-byte clusters | `mkfs.fat -F 32 -s 1` | 563 lines, the same |
| FAT32, 256 MB, 4 KB clusters, fewer than 65,525 | `mkfs.fat -F 32 -s 8` | 1,059 lines, the same |
| FAT32, empty | `mkfs.fat -F 32` | Nothing, the same |

`tests/oracle` reads the same images with the crate, version 0.3.6, and writes what it gets; `tests/vector_test`
reads them here and compares each answer: the stats, every entry of every directory in order, whole files read in
pieces of several sizes, reads after seeks, and paths that open or don't.

```
12744 answers the same as the crate's, 0 differing, 1 planned difference
```

The planned difference is the FAT32 with 4 KB clusters, whose kind this port decides as Linux does.

Damaged copies of each image must each open or be refused, and then list and read through to an end. They have
bytes changed in the first 256 KB, where the boot sector, the table and the first directories are; small cluster
numbers written there, which make rings and chains that share clusters; bytes changed anywhere; or a cut end. Of 2,000
copies, 1,500 opened and were read through, 500 were refused, 344,071 entries were read, and every one ended.

### Changes

[`tests/images/changes.sh`](tests/images/changes.sh) makes empty volumes with `mkfs.fat`, FAT12, FAT16 and FAT32, each with
two sizes of cluster, and random scripts of changes: files and directories made, written at the start, in the middle and
at the end, truncated, moved and removed, with short, long, Japanese and 255-character names, and names that clash with
others' short names. Each script runs here and, through a loop mount, in Linux's vfat driver. The same changes must go
well, `fsck.fat -n` must find nothing in the volume written here, and Linux must read the same tree and bytes from both.

```
72 scripts, 13362 changes made and 9072 refused, 0 scripts with a difference
```

[`tests/images/full.sh`](tests/images/full.sh) fills volumes and root directories until nothing fits, removes half and fills
them again. What is left passes `fsck.fat` each time. It then times n, 2n and 4n of three kinds of work on a FAT32 volume
with 512-byte clusters:

| Work | n | 2n | 4n |
|:--|--:|--:|--:|
| Making 250 files in one directory | 58 ms | 216 ms | 900 ms |
| Writing one file of 8 MB | 39 ms | 67 ms | 140 ms |
| 250 times: open a file, write 20 KB at its end, save | 32 ms | 68 ms | 193 ms |

Each new file reads its whole directory twice, so many files in one directory cost time in proportion to n². Opening a
file and going to its end costs a step for each of its clusters.

### Mounted

[`tests/images/mounted.sh`](tests/images/mounted.sh) mounts the same volume twice, through [`mount`](mount) and through
Linux's vfat driver, and does the same work on both: random scripts of changes, `tar`, a git repository with commits and
`git gc`, SQLite with two kinds of journal, and 4,000 random reads, writes and truncations of one file, each read checked. The
answers, trees and bytes were the same in 8 scripts with 1,490 changes and in every program, and `fsck.fat` found
nothing.

On a FAT32 image with 4 KB clusters, on one machine that was shared with other work:

| | `mount` | Linux vfat |
|:--|--:|--:|
| Writing files of 100, 200 and 400 MB, with a sync | 0.6, 1.3, 2.5 s | 0.4, 0.9, 1.8 s |
| Making 500, 1,000 and 2,000 files in one directory | 0.3, 1.2, 4.8 s | 0.2, 0.7, 2.2 s |

Reading isn't compared, since `mount` reads from its copy in memory.

### Growth of reading

The timings in [`tests/growth`](tests/growth) take n, 2n and 4n copies of one piece of each construct, in images that
Linux fills, and time only the walk, the opening or the reads, the best of 7 rounds:

```
construct         n  us for n      2n         4n     ratios
entries       16000      5181      10874      22334   2.10  2.05
long-names      800      6001      12070      24717   2.01  2.05
nesting         200       229        457        927   2.00  2.03
chain-MiB        16      7792      15943      31617   2.05  1.98
big-MiB          60     14841      29867      59936   2.01  2.01
```

Entries are files in one directory, up to 64,000; long names are 237 characters each, up to 3,200 in one directory;
nesting opens a path through up to 800 directories; a chain is a file of 512-byte clusters, up to 64 MiB read; a big
file has 4 KB clusters, up to 240 MiB. Each doubling about doubles the time.

## Benchmarks

On one x86-64 machine that was shared with other work, with the FAT32 image of the tests, held in memory. The best of
7 rounds:

| | Here | Rust crate |
|:--|--:|--:|
| Walking the tree: 563 entries, every directory listed | 437 µs | 440 µs |
| Reading every file: 3,317,047 bytes, in clusters of 512 bytes | 1,894 µs (1.6 GiB/s) | 793 µs (3.9 GiB/s) |

Reading is slower here because each `read` gives at most one cluster, in a new vector, and the image's clusters are
512 bytes; the crate copies into the caller's buffer.

Compare on your own machine; the quickstart runs both.

## FAQ

### Can it read a USB stick from a stranger?

Yes, and that is what the proofs are for. Every function ends with an error or an answer on any bytes, and never reads
outside the image. What it gives is what the definition gives for those bytes, which for a damaged volume may be
little: an error, or names and bytes that the damage left.

### Why does `..` not work in a path?

A path here only goes down, so that what a path names depends only on the directories along it. Open the parent from
its own path instead. `iter` still gives the `.` and `..` entries.

### Why does `read` give at most one cluster?

So that each call reads one place of the device, and its contract is one cluster's bytes. Call it until it gives an
empty vector.

### Can it break a volume?

The contracts say that a change takes only free clusters and leaves every other cluster in use alone, and every volume
that the tests wrote passes `fsck.fat`. Two things can still go wrong: a crash or a pulled stick in the middle of a
change, as with any FAT driver, and a volume that was damaged before, where two files share a cluster. Keep a copy of
what matters: this is research code.

### Can I mount my USB stick with it?

Yes, with its partition as the image, if nothing else has it mounted and it fits in memory. Use a stick whose files you
can lose.

### Why is the new size not in the directory at once?

`write_all` writes data and the table, and `save` writes the entry, so that many writes cost one change of the directory.
If you forget `save`, the file keeps its old size, and `fsck.fat` finds clusters that no file holds.

### What happens on a crash?

FAT has no journal, and nothing here promises what a crash leaves. New data and clusters are written before the entry that
names them, so a crash should at worst lose clusters or leave a file with its old size, but no proof says so.

### Is it ready for production?

No. See the warning at the top.

### Do I have to read the proofs?

No. The contracts in [`fatfs/src/lib.rt`](fatfs/src/lib.rt) and the lemmas in [`fatfs/specs/Lemmas`](fatfs/specs/Lemmas)
are what a caller needs.

### What happens if I change the code?

`bazel build //...` checks the proofs again, and fails if a contract no longer holds.

### Why is there no CI badge?

Checking the proofs needs a large machine, so they are checked by hand before each commit.

## Security

This is research code, and nobody has audited it. [SECURITY.md](SECURITY.md) says how to report a bug.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). This is a port of [`fatfs`](https://github.com/rafalh/rust-fatfs) by Rafał
Harabień, under the MIT license. [THIRD_PARTY.md](THIRD_PARTY.md) lists what comes from elsewhere.
