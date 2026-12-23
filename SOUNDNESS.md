# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each reading function is an equation with the definition, for any bytes.** For a device whose bytes are `bs`, and
the numbers `g` that its boot sector gives, each function gives exactly what its definition in
[`fatfs/specs`](fatfs/specs) gives, or `Error::Io` if the device itself fails:

| Function | Gives what this gives |
|:--|:--|
| `FileSystem::new` | `volume` of [`Boot.antt`](fatfs/specs/Boot.antt): the boot sector's checks, in the order the code makes them, and the numbers of the volume |
| `iter` | `entries_at` of [`Read.antt`](fatfs/specs/Read.antt): the entries that `entries` of [`Entries.antt`](fatfs/specs/Entries.antt) reads from the directory's bytes, long names joined to their short entries |
| `open_dir`, `open_file` | `open_dir` and `open_at`: one step along each part of the path |
| `read` | `read_file`: the bytes of the file's chain at the position |
| `stats` | `free`: the number of free clusters in the table |

A memory device never fails, so there each is an equation without the `Io` case. A volume that `new` opens is sane:
its numbers are within the limits of `Sane`, and its regions lie in order within the device.

**The tree is what these functions read.** [`Tree.antt`](fatfs/specs/Tree.antt) defines everything on a volume as
`tree`, with the bytes of each file. [`fatfs/specs/Lemmas`](fatfs/specs/Lemmas) joins it to the functions:

- `iter-of-entry` and `iter-of-root`: `iter` of a directory gives the entries of the bytes that the tree reads for it.
- `read-in-tree`: on a sane volume, a `read` at any position of a file whose bytes the tree reads as `c` gives the
  bytes of `c` there, as many as the end of the file, the room or the cluster allow.
- `start-tracks`: a file that `open_file` or `to_file` gives can be read.

**Reading a file costs one step of its chain per cluster.** A `File` keeps the cluster it is at, and the contract of
`read` keeps the invariant that this is the chain's cluster at that index. Only a seek backwards starts from the
first cluster again.

**Nothing panics, nothing reads outside the device, and everything ends**, on any bytes. The library is compiled with
`#![total]`. A chain that runs in a ring gives `Error::Loop` in a directory, and a file stops at its size.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does the definition read a volume as Linux does? | It follows the layout of the format, and in every test it lists the same tree, names and bytes as Linux |
| Does a walk with `iter` and `open_dir` over the whole volume give exactly `tree`? | Each step is proved; the whole walk is tested against Linux |
| Is a volume good, as `Good` says? | Nothing: `Good` is for writing, which is not here yet. Reading needs no good volume |
| Is it fast? | [Benchmarks](README.md#benchmarks) and timings of n, 2n and 4n; nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## A crash

FAT has no journal, so a volume that loses power in the middle of a write can be left with a chain that no entry names,
or an entry whose size its chain doesn't match. The `Device` trait keeps a ghost history of its writes and syncs, so
that a clause about crashes can be stated later; no writing function is here yet, and so no such clause.

## What the proofs rest on

- **The definitions of the format and the tree**, in `Boot.antt`, `Table.antt`, `Entries.antt`, `Read.antt` and
  `Tree.antt` of [`fatfs/specs`](fatfs/specs).
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
