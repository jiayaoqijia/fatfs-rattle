// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The benchmark with the Rust crate `fatfs` 0.3.6: the same walk and reads as bench/src/main.rs, on an image held
//! in memory.
//!
//!     cargo run --release -- IMAGE

use std::io::{Cursor, Read};
use std::time::Instant;

type Fs = fatfs::FileSystem<Cursor<Vec<u8>>>;

const RUNS: u64 = 7;

fn walk(fs: &Fs, read: bool) -> (u64, u64) {
    let mut stack = vec![fs.root_dir()];
    let mut entries: u64 = 0;
    let mut bytes: u64 = 0;
    let mut buf = vec![0u8; 65536];
    while let Some(d) = stack.pop() {
        for e in d.iter() {
            let e = match e {
                Ok(e) => e,
                Err(_) => break,
            };
            let name = e.file_name();
            if name == "." || name == ".." {
                continue;
            }
            entries += 1;
            if e.is_dir() {
                stack.push(e.to_dir());
            } else if read {
                let mut f = e.to_file();
                loop {
                    match f.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => bytes += n as u64,
                    }
                }
            }
        }
    }
    (entries, bytes)
}

fn best(fs: &Fs, read: bool) -> (u64, u64, u64) {
    let mut low = u64::MAX;
    let mut got = (0, 0);
    for _ in 0..RUNS {
        let t = Instant::now();
        got = walk(fs, read);
        low = low.min(t.elapsed().as_nanos() as u64);
    }
    (low, got.0, got.1)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    let data = std::fs::read(&path).expect("cannot read the image");
    let fs = fatfs::FileSystem::new(Cursor::new(data), fatfs::FsOptions::new()).expect("the volume does not open");
    let (walk_ns, entries, _) = best(&fs, false);
    let (read_ns, _, bytes) = best(&fs, true);
    println!("{} entries, {} bytes", entries, bytes);
    println!("walk  {:>10} us", walk_ns / 1000);
    println!("read  {:>10} us  {} MiB/s", read_ns / 1000, bytes / (read_ns / 1000 + 1) * 1000000 / 1048576);
}
