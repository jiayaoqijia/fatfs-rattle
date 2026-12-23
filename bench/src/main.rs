// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The benchmark: opens a FAT image from memory, walks its whole tree and reads every file, in reads of 64 KiB.
//! It prints the best of 7 rounds, for the walk alone and for the walk with the reads. bench/rust does the same with
//! the Rust crate `fatfs` 0.3.6.
//!
//!     bench IMAGE [PATH]
//!
//! With a PATH, it times instead opening the file at PATH and reading it to its end.

use fatfs::{Dir, Entry, Error, FileSystem, MemDevice};
use std::time::Instant;

type Fs = FileSystem<MemDevice>;

const RUNS: u64 = 7;

// Reads the file that the entry names to its end, and gives the number of bytes.
fn read_all(fs: &Fs, e: &Entry) -> u64 {
    let mut f = e.to_file();
    let mut n: u64 = 0;
    let mut steps: u64 = 0;
    while steps < e.len() + 1 {
        match fs.read(&mut f, 65536) {
            Ok(b) => {
                if b.len() == 0 {
                    break;
                }
                n += b.len() as u64;
            }
            Err(_) => break,
        }
        steps += 1;
    }
    n
}

// Walks the tree from the root, with a stack of directories, and gives the number of entries and of bytes read.
fn walk(fs: &Fs, read: bool) -> (u64, u64) {
    let mut stack: Vec<Dir> = Vec::new();
    stack.push(fs.root_dir());
    let mut entries: u64 = 0;
    let mut bytes: u64 = 0;
    let mut budget: u64 = 1 << 24;
    while budget > 0 {
        budget -= 1;
        let d = match stack.pop() {
            Some(d) => d,
            None => break,
        };
        let list: Vec<Entry> = match fs.iter(&d) {
            Ok(l) => l,
            Err(_) => continue,
        };
        for e in &list {
            let name = e.name();
            if name == b"." || name == b".." {
                continue;
            }
            entries += 1;
            if e.is_dir() {
                stack.push(e.to_dir());
            } else if read {
                bytes += read_all(fs, e);
            }
        }
    }
    (entries, bytes)
}

fn best(fs: &Fs, read: bool) -> (u64, u64, u64) {
    let mut low: u64 = u64::MAX;
    let mut got = (0, 0);
    let mut i: u64 = 0;
    while i < RUNS {
        let t = Instant::now();
        got = walk(fs, read);
        let ns = t.elapsed().as_nanos() as u64;
        if ns < low {
            low = ns;
        }
        i += 1;
    }
    (low, got.0, got.1)
}

// Opens the file at the path from the root and reads it to its end, the best of 7 rounds.
fn best_open(fs: &Fs, path: &[u8]) -> (u64, u64) {
    let mut low: u64 = u64::MAX;
    let mut got: u64 = 0;
    let mut i: u64 = 0;
    while i < RUNS {
        let t = Instant::now();
        got = match fs.open_file(&fs.root_dir(), path) {
            Ok(mut f) => {
                let mut n: u64 = 0;
                let mut steps: u64 = 0;
                while steps < f.len() + 1 {
                    match fs.read(&mut f, 65536) {
                        Ok(b) => {
                            if b.len() == 0 {
                                break;
                            }
                            n += b.len() as u64;
                        }
                        Err(_) => break,
                    }
                    steps += 1;
                }
                n
            }
            Err(_) => 0,
        };
        let ns = t.elapsed().as_nanos() as u64;
        if ns < low {
            low = ns;
        }
        i += 1;
    }
    (low, got)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let fs: Fs = match FileSystem::new(MemDevice::from_bytes(data)) {
        Ok(fs) => fs,
        Err(_) => {
            println!("the volume does not open");
            std::process::exit(1);
        }
    };
    if let Some(p) = std::env::args().nth(2) {
        let (ns, n) = best_open(&fs, p.as_bytes());
        println!("{} bytes", n);
        println!("open  {:>10} us", ns / 1000);
        return;
    }
    let (walk_ns, entries, _) = best(&fs, false);
    let (read_ns, _, bytes) = best(&fs, true);
    println!("{} entries, {} bytes", entries, bytes);
    println!("walk  {:>10} us", walk_ns / 1000);
    println!("read  {:>10} us  {} MiB/s", read_ns / 1000, bytes / (read_ns / 1000 + 1) * 1000000 / 1048576);
}
