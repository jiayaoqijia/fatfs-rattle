<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">fatfs-rattle</h1>

<p align="center">
  <strong>A reader of FAT12, FAT16 and FAT32 volumes with long names, with proofs. It doesn't write yet.</strong>
  <br />
  The Rust crate <a href="https://github.com/rafalh/rust-fatfs"><code>fatfs</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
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
> **Proved:** each reading function, `FileSystem::new`, `iter`, `open_dir`, `open_file`, `read` and `stats`, gives
> exactly what a definition over the device's bytes gives, for any bytes at all, damaged or not. On any bytes it ends
> with an error or an answer, never a panic, a read outside the device or an endless loop, even where a table holds a
> ring. The tree of a volume, every path with the bytes of each file, is defined from the same pieces, and theorems
> join the two: `iter` of a directory gives the entries of the bytes that the tree reads for it, and on a volume that
> opens, `read` at any position of a file gives the tree's bytes there. A file keeps the cluster it is at, with the
> invariant that it is the chain's cluster at that place, so reading a file of n clusters takes n steps of the chain.
> **Only tested:** that a walk of the whole volume with `iter` and `open_dir` gives exactly the tree, since each step
> is proved but the whole walk is not; and that the definition reads a volume as Linux does. Images made by `mkfs.fat`
> and filled by Linux list the same 2,066 paths, sizes and bytes here as through Linux's vfat driver, and 12,744
> answers are the same as the crate's.
> **Missing:** writing (`create_file`, `create_dir`, `write`, `truncate`, `remove`, `rename`, `flush`), so this is a
> reader only; time stamps, the volume label, FSInfo, partition tables and exFAT; and a device other than memory, though the
> trait `Device` is public. **Differs:** names are compared ignoring the case of ASCII letters only; empty parts of a
> path are passed over, and `.` and `..` are not steps of a path; `seek` stops at the size; `read` gives at most the
> rest of one cluster; and the kind of FAT is decided as Linux decides it, so a FAT32 with few clusters opens.
> **Limits:** a whole image is held in memory. Timings of n, 2n and 4n grow about twice for each doubling, for every
> construct of the format: see [Tests](#tests).

## Features

- Reads FAT12, FAT16 and FAT32, with long names in UTF-16 given as UTF-8, and short names with their case flags.
- Lists directories, opens files and directories by path from any directory, reads and seeks, and counts free
  clusters.
- Every function is an equation with the definition in [`fatfs/specs`](fatfs/specs), for any bytes, and ends on any
  bytes: a stick from a stranger can't make it panic, read outside the image or loop.
- A file keeps its place in its chain, so reading it through costs time in proportion to its size.
- The device is a trait with a ghost history of writes and syncs, for writing, which is missing so far.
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

# Images read here, through Linux, and with the Rust crate; damaged copies of them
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

## Formal verification

Rattle checks a proof for each program that it builds. Each public function has a contract in
[`fatfs/src/lib.rt`](fatfs/src/lib.rt), and the contracts name the definitions in [`fatfs/specs`](fatfs/specs). They fit
on three pages:

| Definition | What it says |
|:--|:--|
| [`Boot.antt`](fatfs/specs/Boot.antt) | Which boot sectors describe a volume, checked in the order the code checks them, and the numbers they give: sizes, where the table, the root and the data start, the kind of FAT |
| [`Table.antt`](fatfs/specs/Table.antt) | The table as a map from each cluster to the next one, free, bad or the end, and the chain from a cluster |
| [`Entries.antt`](fatfs/specs/Entries.antt) | The entries of a directory's bytes: short names, long names joined to their short entry by its checksum, attributes, first cluster and size |
| [`Read.antt`](fatfs/specs/Read.antt) | What each reading function gives: the entries of a directory, a step along a path, the bytes of a file at a position, the free clusters |
| [`Tree.antt`](fatfs/specs/Tree.antt) | Everything on a volume as a tree of paths with the bytes of each file, and what makes a volume good |

### What is proved

**Each function is an equation with its definition, for any bytes.** If the device's bytes are `bs` and the boot sector
gives the numbers `g`, then `iter` gives `entries_at bs g d`, `open_dir` and `open_file` give `open_dir` and `open_at`
of the path, `read` gives `read_file bs g first size pos n`, and `stats` gives `free bs g`. A device that may fail can
also give `Error::Io` instead; a `MemDevice` never fails. `FileSystem::new` gives an error exactly when `volume bs` of
[`Boot.antt`](fatfs/specs/Boot.antt) does, the same error, and a volume that opens is sane: its numbers are within
limits, and its regions lie in order within the device.

**No promise rests on the volume being good.** Real sticks often have clusters that no file holds, or two names in a
directory that differ only in case. The contracts hold for those as for any bytes. `Good` in
[`Tree.antt`](fatfs/specs/Tree.antt) says what writing will need and keep: every chain ends where its size says, no two
share a cluster, every cluster in use is in a chain, no two names in a directory clash, and the copies of the table
are alike if mirroring is on, or only the active one counts if it is off. The reader reads the active copy.

**The tree is what the functions read.** The theorems in [`fatfs/specs/Lemmas`](fatfs/specs/Lemmas) join the
definition of the tree to the functions: `iter-of-entry` and `iter-of-root` say that `iter` gives the entries of the
bytes that the tree reads for a directory, and `read-in-tree` that on a volume that opens, a `read` at any position of a
file whose bytes the tree reads as `c` gives the bytes of `c` there. The [example](example/src/head.rt) proves its own
contract with `read-in-tree`.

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
| Is it fast? | [Benchmarks](#benchmarks) and timings of n, 2n and 4n; nothing is proved |

[SOUNDNESS.md](SOUNDNESS.md) says what the proofs rest on, and why there is no clause about crashes.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Specification | Proofs |
|--:|--:|--:|--:|
| 1,190 | 196 | 530 | 1,804 |

The definition came first, as a function from the device's bytes to a tree of names and contents, and each function's
contract is then one equation with a part of it. The hardest part to state was a ring in the table: a chain is followed
with fuel of as many steps as the volume has clusters, so every definition ends, and the code follows the same count.

The theorem that a read gives the tree's bytes needed the most lemmas: that the clusters of a file's chain are the ones
that `along` reaches from its start, that each lies within the device and is a whole cluster long, and so that the bytes
at a position are those of the cluster at that position divided by the cluster's size.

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
| `io::Error` | `fatfs::Error`: `Io`, `Boot`, `Chain`, `Short`, `Loop`, `NotFound`, `IsDir`, `NotDir` |

### What is missing

- Writing: `create_file`, `create_dir`, `write`, `truncate`, `remove`, `rename` and `flush`, and `format_volume`.
- Time stamps, the volume label and the FSInfo sector.
- A device other than memory: a file on disk or a block device. The trait `Device` is public, with its contracts.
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
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/images`](tests/images) | Images made by `mkfs.fat` and filled by Linux, and two small ones to start from |
| [`tests/oracle`](tests/oracle) | A Rust program that writes the crate's answers on those images |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, lists images and reads damaged ones |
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

### When does writing come?

Next. Its contracts will say that a good volume stays good, that the named thing changes as asked and that everything
else stays as it was, and that no free cluster is lost or used twice.

### What happens on a crash?

FAT has no journal, and nothing here promises what a crash leaves. The device keeps a ghost history of its writes and
syncs, so that a clause can say it later.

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
