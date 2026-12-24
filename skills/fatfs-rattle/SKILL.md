---
name: fatfs-rattle
description: "Use fatfs-rattle, a proved port of the Rust crate `fatfs` for Rattle: FAT12, FAT16 and FAT32 volumes with long names, read and written on a device of bytes. Use when Rattle code (.rt files) needs to list, read, make, change or remove files on a FAT image, a USB stick or an SD card, when the bytes may come from anyone, or when porting Rust code that uses `fatfs`."
license: GPL-3.0-only
---

# fatfs-rattle

Reads and writes FAT12, FAT16 and FAT32 volumes with long names: the directories, the files by path, and the bytes of
each file. Every reading function gives exactly what a definition over the device's bytes gives, for any bytes, and that is proved. On
any bytes it ends with an error or an answer, never a panic, a read outside the device or an endless loop. The writing
functions have contracts that say what changes and what doesn't. None says anything about a crash.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `fatfs-rattle`. If there is none, clone `https://github.com/jiayaoqijia/fatfs-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "fatfs_rattle")
   local_path_override(module_name = "fatfs_rattle", path = "../fatfs-rattle")
   ```

3. Add `"@fatfs_rattle//fatfs"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program, with a function whose contract is proved from the library's theorem.
Copy from it, since every build of the library checks it.

## Call it

```rattle
use fatfs::{FileSystem, MemDevice};

let fs = FileSystem::new(MemDevice::from_bytes(image))?;  // Error::Boot(why) if the boot sector describes no volume
let root = fs.root_dir();
for e in fs.iter(&root)? {                                // with "." and ".." in directories other than the root
    let _ = (e.name(), e.short_name(), e.is_dir(), e.len());
}
let docs = fs.open_dir(&root, b"Docs")?;                  // NotFound, NotDir
let mut f = fs.open_file(&docs, b"notes/today.txt")?;     // NotFound, IsDir, NotDir
loop {
    let b = fs.read(&mut f, 65536)?;                      // at most to the end of the cluster
    if b.is_empty() { break; }                            // the end of the file
}
f.seek(0);                                                // clamps to the size; only a seek back starts anew
let free = fs.stats()?;                                   // free clusters
```

To change a volume:

```rattle
fs.create_dir(&root, b"Logs")?;                           // Exists, Name, NotFound, Full, RootFull
let mut h = fs.create_file(&root, b"Logs/today.txt")?;    // or fs.open_rw(&root, path)? for one that is there
fs.write_all(&mut h, data)?;                              // at the position; TooBig, Full
fs.save(&mut h)?;                                         // needed: writes the size to the directory
h.seek(10); fs.truncate(&mut h)?;                         // ends the file at the position, saves too
fs.rename(&root, b"a.txt", &root, b"Logs/b.txt")?;        // never replaces: Exists; IntoItself
fs.remove(&root, b"old")?;                                // a file or an empty directory: NotEmpty
fs.flush()?;                                              // FAT32's count of free clusters, and a sync
let image = fs.device().contents();
```

- **Call `save` after `write_all`**, or the file keeps its old size and `fsck.fat` finds lost clusters.
- **`write_all` requires `Usable`** of the handle's file: `Tracks` on this volume, and a position within the size. A new
  handle has it (`fresh`), and `write_all` keeps it (`kept`). After any other change of the volume, call `h.forget()`,
  whose result tracks on every volume.
- Making n files in one directory costs time in proportion to n², since each change reads the whole directory.

- **Paths** are split at `/`, and empty parts are passed over, so `/a//b` is `a/b`. `.` and `..` are not steps of a
  path. Names match their long or their short name, ignoring the case of ASCII letters only.
- **`read` gives at most one cluster's bytes.** Loop until it gives an empty vector. Each call costs one step of the
  chain, since the file keeps the cluster it is at.
- **The kind of FAT** is decided as Linux decides it: FAT32 if the 16-bit count of sectors per FAT is 0, otherwise
  FAT12 below 4085 clusters and FAT16 above.
- **Errors**: `Io` (the device failed), `Boot(why)`, `Chain(n)` (a chain leaves the volume at cluster `n`), `Short(n)`
  (a chain ends before the size), `Loop(n)` (a directory's chain runs in a ring), `NotFound`, `IsDir`, `NotDir`, and for changes `Full`, `RootFull`,
  `Name`, `Exists`, `NotEmpty`, `IntoItself`, `TooBig`, `SmallTable`.
- `MemDevice` holds the whole image in memory. `FileDevice::open(path)` is an image file or a block device, with a copy in
  memory: its writes go to the disk at once, and `flush` syncs. For another place, implement the trait `Device`.
- To let any program use a volume, mount it: `sudo mount/fatfs-mount IMAGE FOLDER`, and `sudo umount FOLDER` to end.
- There are no time stamps (new entries say January 1, 1980), no volume label, no partition table and no exFAT. The
  README lists what is missing.

## Prove with it

`Rattle.fatfs.specs` has the definitions. A proof sees a `FileSystem` as a pair of its device and a `Geometry` (the
numbers of the boot sector: `sector`, `cluster`, `clusters`, `kind`, `fat_at`, `root_at`, `data_at`, …), a `Dir` as
the number of its first cluster (0 for the root), an `Entry` as an `Entry` with `name`, `short_name`, `attrs`, `first`
and `size`, and a `File` as a `File` with `first`, `size` and `pos`. A `MemDevice`'s bytes are its field `data`.

| Word | Meaning |
|:--|:--|
| `volume bs` | What `FileSystem::new` gives: the `Geometry`, or `Err (Boot why)` |
| `entries_at bs g d` | What `iter` gives for the directory at `d` |
| `open_dir bs g d path`, `open_file bs g d path` | The directory, or the entry of the file, at `path` from `d` |
| `read_file bs g first size pos n` | The bytes that `read` gives |
| `free bs g` | The number of free clusters |
| `tree bs g` | Everything on the volume, as `Item`s with a path, an entry and the bytes of each file |
| `file_bytes bs g e`, `dir_bytes bs g e` | The bytes of the file or directory that an entry names |
| `Got faulty r spec` | `r ≡ spec`, or the device may fail and `r ≡ Err Io` |
| `Sane g size`, `Tracks bs g f` | A volume's numbers are within limits; a file's kept cluster is the chain's |

| After | The fact is (a step is named after the call and what it binds, as `known.read`) |
|:--|:--|
| `fs.iter(&d)` | `known.iter.ensures.value : Got (faulty fs.0) result (entries_at (bytes fs.0) fs.1 d)` |
| `fs.read(&mut f, n)` | `ensures.value`, the same with `read_file … f.old.first f.old.size f.old.pos n`; `kept`: `Tracks` of `f.new` |
| `fs.write_all(&mut h, d)` | `ensures.written` : `WrittenAll` if `Ok`; `ensures.kept` : `Usable`; `ensures.spared`, also after an error |
| `fs.save(&mut h)`, `fs.remove(…)`, … | `ensures.done` : `ResizedIn`, `Removed`, `Created`, `CreatedDir`, `Renamed`, `Cut` of the bytes before and after |
| `fs.sane()` | `known.sane-X.ensures.sane : Sane fs.1 (length (bytes fs.0))` |
| `e.to_file()` | `value : result ≡ start e.first e.size`, and `fresh`: `Tracks` of it on any bytes |

A loop that reads a file needs the invariant `Tracks now.fs.now.0.data now.fs.now.1 now.f`, which `read`'s `kept`
clause keeps. The lemmas for callers are under `Rattle.fatfs.specs.Lemmas`:

| Lemma | Says |
|:--|:--|
| `Dirs.iter-of-entry bs g e` | `entries_at bs g e.first` is `entries` of `dir_bytes bs g e` |
| `Dirs.iter-of-root bs g` | `entries_at bs g 0` is `entries` of `root_bytes bs g` |
| `Dirs.open-empty bs g d` | An empty path names the directory it starts from |
| `Files.start-tracks bs g first size` | A file at its start can be read |
| `Files.read-in-tree bs g e c pos n S h` | If `Sane g (length bs)` and `file_bytes bs g e ≡ Ok c`, then `read_file bs g e.first e.size pos n ≡ Ok (take (min3 n (e.size - pos) (g.cluster - pos % g.cluster)) (drop pos c))` |
| `Steps.write-then-read` | After `write_all` and `save`, `file_bytes` of the file's entry is the old bytes with the new ones over or after them |
| `Steps.removed-whole`, `created-others`, `made-dir-others`, `cut-others`, `renamed-others` | What each change leaves of every other cluster in use |

[`example/proofs/Head.antt`](../../example/proofs/Head.antt) proves with `read-in-tree` that the first read of a file
gives the start of its bytes in the tree. Copy it.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about a quarter of an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
