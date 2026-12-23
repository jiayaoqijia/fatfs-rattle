// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Makes a small FAT12 volume in memory, opens it, lists its tree, reads its files by path, and reads one through
//! `head`, whose contract the library's theorem proves.

mod head;

use fatfs::{FileSystem, MemDevice};

fn le16(v: &mut Vec<u8>, x: u16) {
    v.push(x as u8);
    v.push((x >> 8) as u8);
}

fn le32(v: &mut Vec<u8>, x: u32) {
    le16(v, x as u16);
    le16(v, (x >> 16) as u16);
}

fn pad(v: &mut Vec<u8>, to: usize) {
    while v.len() < to {
        v.push(0);
    }
}

// A short entry: the 11 bytes of its name, its attributes, first cluster and size.
fn entry(v: &mut Vec<u8>, name: &[u8; 11], attrs: u8, first: u16, size: u32) {
    v.extend_from_slice(name);
    v.push(attrs);
    pad(v, v.len() + 14);
    le16(v, first);
    le32(v, size);
}

// The long-name entry before a short one, for a name of at most 13 characters.
fn long_entry(v: &mut Vec<u8>, name: &str, short: &[u8; 11]) {
    let mut sum: u8 = 0;
    for &b in short {
        sum = (sum >> 1 | sum << 7).wrapping_add(b);
    }
    let mut units: Vec<u16> = name.encode_utf16().collect();
    if units.len() < 13 {
        units.push(0);
    }
    while units.len() < 13 {
        units.push(0xffff);
    }
    v.push(0x41);
    for &u in &units[0..5] {
        le16(v, u);
    }
    v.push(0x0f);
    v.push(0);
    v.push(sum);
    for &u in &units[5..11] {
        le16(v, u);
    }
    le16(v, 0);
    for &u in &units[11..13] {
        le16(v, u);
    }
}

// 256 sectors of 512 bytes: a boot sector, two tables of one sector, a root of 64 entries, and clusters of one sector.
fn volume() -> Vec<u8> {
    let mut v = vec![0xeb, 0x3c, 0x90];
    v.extend_from_slice(b"RATTLE  ");
    le16(&mut v, 512);
    v.push(1);
    le16(&mut v, 1);
    v.push(2);
    le16(&mut v, 64);
    le16(&mut v, 256);
    v.push(0xf8);
    le16(&mut v, 1);
    pad(&mut v, 510);
    v.push(0x55);
    v.push(0xaa);
    // Each table: the media and end marks, then clusters 2, 3 and 4, each a chain of one.
    for _ in 0..2 {
        let at = v.len();
        v.extend_from_slice(&[0xf8, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x0f]);
        pad(&mut v, at + 512);
    }
    let root = v.len();
    long_entry(&mut v, "Hello.txt", b"HELLO   TXT");
    entry(&mut v, b"HELLO   TXT", 0x20, 2, 11);
    entry(&mut v, b"DOCS       ", 0x10, 3, 0);
    pad(&mut v, root + 64 * 32);
    let data = v.len();
    v.extend_from_slice(b"hello, FAT\n");
    pad(&mut v, data + 512);
    entry(&mut v, b".          ", 0x10, 3, 0);
    entry(&mut v, b"..         ", 0x10, 0, 0);
    entry(&mut v, b"NOTE    TXT", 0x20, 4, 5);
    pad(&mut v, data + 1024);
    v.extend_from_slice(b"note\n");
    pad(&mut v, 256 * 512);
    v
}

fn main() {
    let fs = FileSystem::new(MemDevice::from_bytes(volume())).unwrap();
    let (cluster, clusters) = fs.geometry();
    println!("FAT12, {} clusters of {} bytes, {} free", clusters, cluster, fs.stats().unwrap());

    let root = fs.root_dir();
    for e in fs.iter(&root).unwrap() {
        let kind = if e.is_dir() { "dir " } else { "file" };
        println!("{} {} ({}), {} bytes", kind, String::from_utf8_lossy(&e.name()),
            String::from_utf8_lossy(&e.short_name()), e.len());
    }

    // Names are found without regard to the case of ASCII letters, by their long or short name.
    for path in ["hello.txt", "HELLO.TXT", "docs/note.txt", "/Docs//NOTE.TXT"] {
        let mut f = fs.open_file(&root, path.as_bytes()).unwrap();
        let mut text = Vec::new();
        loop {
            let b = fs.read(&mut f, 4).unwrap();
            if b.is_empty() {
                break;
            }
            text.extend_from_slice(&b);
        }
        println!("{}: {:?}", path, String::from_utf8_lossy(&text));
    }

    // "." and ".." are not steps of a path, and a missing name is an error.
    assert!(fs.open_file(&root, b"docs/../hello.txt").is_err());
    assert!(fs.open_file(&root, b"missing.txt").is_err());

    // A file found by `iter`, read through the proved `head`.
    let first = &fs.iter(&root).unwrap()[0];
    println!("head: {:?}", String::from_utf8_lossy(&head::head(&fs, first, 5).unwrap()));
}
