// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs a script of changes on a FAT image and writes the image back.
//
//     write_test IMAGE SCRIPT OUT
//
// One change a line, with paths in hexadecimal:
//
//     mkdir PATH | create PATH | write PATH POS SEED LENGTH | trunc PATH SIZE | rm PATH | mv PATH PATH | flush
//
// `write` opens the file, writes LENGTH bytes that SEED gives at POS, and saves it. An answer a line: "ok" or why not.
// The time that the script took goes to standard error, without reading and writing the image.

use fatfs::{Error, FileSystem, MemDevice};

type Fs = FileSystem<MemDevice>;

fn number(f: &str) -> u64 {
    let mut v: u64 = 0;
    for &c in f.as_bytes() {
        v = v.wrapping_mul(10).wrapping_add((c.wrapping_sub(b'0')) as u64);
    }
    v
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c.wrapping_sub(b'0') } else { c.wrapping_sub(b'a').wrapping_add(10) }
}

fn unhex(f: &str) -> Vec<u8> {
    let b = f.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < b.len() {
        out.push(digit(b[i]).wrapping_mul(16).wrapping_add(digit(b[i + 1])));
        i += 2;
    }
    out
}

// The bytes that a seed gives: test/images/changes.py makes the same.
fn pattern(seed: u64, n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    let mut x = seed;
    let mut i = 0;
    while i < n {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push((x >> 33) as u8);
        i += 1;
    }
    out
}

fn why(e: &Error) -> &'static str {
    match e {
        Error::Io => "io",
        Error::Boot(_) => "boot",
        Error::Chain(_) => "chain",
        Error::Short(_) => "short",
        Error::Loop(_) => "loop",
        Error::NotFound => "not found",
        Error::IsDir => "is a directory",
        Error::NotDir => "not a directory",
        Error::Full => "full",
        Error::RootFull => "root full",
        Error::Name => "name",
        Error::Exists => "exists",
        Error::NotEmpty => "not empty",
        Error::IntoItself => "into itself",
        Error::TooBig => "too big",
        Error::SmallTable => "small table",
    }
}

fn write(fs: &mut Fs, path: &[u8], pos: u64, data: &[u8]) -> Result<(), Error> {
    let root = fs.root_dir();
    let mut h = match fs.open_rw(&root, path) {
        Ok(h) => h,
        Err(e) => return Err(e),
    };
    h.seek(pos);
    match fs.write_all(&mut h, data) {
        Ok(_) => fs.save(&mut h),
        Err(e) => {
            // What went in before the volume was full stays, as Linux has it.
            match fs.save(&mut h) {
                Ok(_) => Err(e),
                Err(e2) => Err(e2),
            }
        }
    }
}

fn trunc(fs: &mut Fs, path: &[u8], size: u64) -> Result<(), Error> {
    let root = fs.root_dir();
    let mut h = match fs.open_rw(&root, path) {
        Ok(h) => h,
        Err(e) => return Err(e),
    };
    h.seek(size);
    fs.truncate(&mut h)
}

fn done<T>(r: Result<T, Error>) -> Result<(), Error> {
    match r {
        Ok(_) => Ok(()),
        Err(e) => Err(e),
    }
}

fn change(fs: &mut Fs, w: &[&str]) -> Result<(), Error> {
    let root = fs.root_dir();
    if w.len() == 2 && w[0] == "mkdir" {
        return done(fs.create_dir(&root, &unhex(w[1])));
    }
    if w.len() == 2 && w[0] == "create" {
        return done(fs.create_file(&root, &unhex(w[1])));
    }
    if w.len() == 5 && w[0] == "write" {
        return write(fs, &unhex(w[1]), number(w[2]), &pattern(number(w[3]), number(w[4])));
    }
    if w.len() == 3 && w[0] == "trunc" {
        return trunc(fs, &unhex(w[1]), number(w[2]));
    }
    if w.len() == 2 && w[0] == "rm" {
        return fs.remove(&root, &unhex(w[1]));
    }
    if w.len() == 3 && w[0] == "mv" {
        return fs.rename(&root, &unhex(w[1]), &root, &unhex(w[2]));
    }
    fs.flush()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        println!("write_test IMAGE SCRIPT OUT");
        std::process::exit(2);
    }
    let image = std::fs::read(&args[1]).unwrap();
    let script = std::fs::read_to_string(&args[2]).unwrap();
    let mut fs = match FileSystem::new(MemDevice::from_bytes(image)) {
        Ok(fs) => fs,
        Err(e) => {
            println!("does not open: {}", why(&e));
            std::process::exit(1);
        }
    };
    let start = std::time::Instant::now();
    let mut answers = String::new();
    for line in script.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match change(&mut fs, &words) {
            Ok(_) => answers.push_str("ok\n"),
            Err(e) => {
                answers.push_str(why(&e));
                answers.push_str("\n");
            }
        }
    }
    eprintln!("{} us", start.elapsed().as_micros());
    print!("{}", answers);
    std::fs::write(&args[3], fs.device().contents()).unwrap();
}
