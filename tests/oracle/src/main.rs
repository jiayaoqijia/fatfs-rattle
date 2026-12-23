// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `fatfs` 0.3.6 on FAT images.
//!
//!     oracle IMAGES OUT
//!
//! IMAGES is a folder of `NAME.img` files, as tests/images/make.sh makes them. Each line of OUT is a letter and fields
//! split by spaces. Names and paths are written in hexadecimal, and `.` stands for an empty one.
//!
//! - `i NAME` starts an image, the file `NAME.img`. Then `t CLUSTER CLUSTERS FREE` from `stats`, or `t -` if the
//!   volume does not open.
//! - `e PATH NAME SHORT DIR SIZE` is the next entry of the directory at PATH, in the order that `iter` gives them,
//!   with "." and "..": its name, short name, 1 for a directory and 0 for a file, and size.
//! - `c PATH COUNT` follows them: how many entries the directory has.
//! - `r PATH CHUNK SIZE DIGEST` reads the whole file at PATH in reads of CHUNK bytes: how many bytes, and their digest.
//! - `p PATH POS N SIZE DIGEST` moves to POS in the file at PATH and reads until it has N bytes or the file ends.
//! - `o PATH KIND CODE` opens PATH as a file (KIND 0) or a directory (KIND 1): CODE 0 if it opens, else 1.
//!
//! The digest is FNV-1a of 64 bits, in hexadecimal.

use std::io::{Cursor, Read, Seek, SeekFrom, Write};

type Fs = fatfs::FileSystem<Cursor<Vec<u8>>>;
type Dir<'a> = fatfs::Dir<'a, Cursor<Vec<u8>>>;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        if end == 0 { 0 } else { self.next() % end }
    }
}

fn fnv(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn hex(b: &[u8]) -> String {
    if b.is_empty() {
        return ".".to_string();
    }
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

fn read_all(f: &mut fatfs::File<Cursor<Vec<u8>>>, chunk: usize, limit: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buf = vec![0u8; chunk];
    while out.len() < limit {
        let want = chunk.min(limit - out.len());
        match f.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
        }
    }
    out
}

struct Out {
    lines: Vec<u8>,
}

impl Out {
    fn line(&mut self, s: String) {
        self.lines.extend_from_slice(s.as_bytes());
        self.lines.push(b'\n');
    }
}

fn walk(fs: &Fs, dir: &Dir, path: &str, out: &mut Out, rnd: &mut Random) {
    let mut subdirs = Vec::new();
    let mut files = Vec::new();
    let mut count = 0;
    for e in dir.iter() {
        let e = match e {
            Ok(e) => e,
            Err(_) => break,
        };
        count += 1;
        let name = e.file_name();
        out.line(format!(
            "e {} {} {} {} {}",
            hex(path.as_bytes()),
            hex(name.as_bytes()),
            hex(e.short_file_name().as_bytes()),
            if e.is_dir() { 1 } else { 0 },
            e.len()
        ));
        if name == "." || name == ".." {
            continue;
        }
        let full = format!("{}/{}", path, name);
        if e.is_dir() {
            subdirs.push(full);
        } else {
            files.push((full, e.len()));
        }
    }
    out.line(format!("c {} {}", hex(path.as_bytes()), count));
    for (full, size) in &files {
        let rel = full.trim_start_matches('/');
        for &chunk in &[1usize, 512, 4096, 65536] {
            if chunk == 1 && *size > 20000 {
                continue;
            }
            let mut f = fs.root_dir().open_file(rel).unwrap();
            let data = read_all(&mut f, chunk, usize::MAX);
            out.line(format!("r {} {} {} {:016x}", hex(full.as_bytes()), chunk, data.len(), fnv(&data)));
        }
        for _ in 0..3 {
            let pos = rnd.below(size + 2);
            let n = 1 + rnd.below(9000) as usize;
            let mut f = fs.root_dir().open_file(rel).unwrap();
            if f.seek(SeekFrom::Start(pos)).is_err() {
                continue;
            }
            let data = read_all(&mut f, 3000, n);
            out.line(format!("p {} {} {} {} {:016x}", hex(full.as_bytes()), pos, n, data.len(), fnv(&data)));
        }
        let upper = rel.to_ascii_uppercase();
        for p in [rel.to_string(), format!("/{}", rel), upper, format!("{}x", rel)] {
            let code = if fs.root_dir().open_file(&p).is_ok() { 0 } else { 1 };
            out.line(format!("o {} 0 {}", hex(p.as_bytes()), code));
        }
        let code = if fs.root_dir().open_dir(rel).is_ok() { 0 } else { 1 };
        out.line(format!("o {} 1 {}", hex(rel.as_bytes()), code));
    }
    for full in &subdirs {
        let rel = full.trim_start_matches('/');
        let code = if fs.root_dir().open_file(rel).is_ok() { 0 } else { 1 };
        out.line(format!("o {} 0 {}", hex(rel.as_bytes()), code));
        let sub = match fs.root_dir().open_dir(rel) {
            Ok(d) => d,
            Err(_) => continue,
        };
        let code = if fs.root_dir().open_dir(&rel.to_ascii_uppercase()).is_ok() { 0 } else { 1 };
        out.line(format!("o {} 1 {}", hex(rel.to_ascii_uppercase().as_bytes()), code));
        walk(fs, &sub, full, out, rnd);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: oracle IMAGES OUT");
        std::process::exit(2);
    }
    let mut names: Vec<String> = std::fs::read_dir(&args[1])
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".img"))
        .collect();
    names.sort();
    let mut out = Out { lines: Vec::new() };
    let mut rnd = Random { state: 7 };
    for name in &names {
        let bytes = std::fs::read(format!("{}/{}", args[1], name)).unwrap();
        out.line(format!("i {}", name.trim_end_matches(".img")));
        let fs = match fatfs::FileSystem::new(Cursor::new(bytes), fatfs::FsOptions::new()) {
            Ok(fs) => fs,
            Err(_) => {
                out.line("t -".to_string());
                continue;
            }
        };
        match fs.stats() {
            Ok(s) => out.line(format!("t {} {} {}", s.cluster_size(), s.total_clusters(), s.free_clusters())),
            Err(_) => out.line("t -".to_string()),
        }
        let root = fs.root_dir();
        walk(&fs, &root, "", &mut out, &mut rnd);
    }
    if let Some(parent) = std::path::Path::new(&args[2]).parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::File::create(&args[2]).unwrap().write_all(&out.lines).unwrap();
}
