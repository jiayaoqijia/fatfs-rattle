// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Three runs over FAT images, which tests/images/make.sh makes with mkfs.fat and fills through Linux.
//
//     vector_test check IMAGES ANSWERS   compares each answer that tests/oracle wrote, as its first lines say
//     vector_test list IMAGE             lists the tree as tests/images/list.py lists a mounted volume
//     vector_test damage IMAGES ROUNDS   damages each image ROUNDS times, and reads all that opens
//     vector_test open IMAGE PATH        reads the file at PATH: its size and digest
//
// In a damaged image that opens, the whole tree is walked and every file read to its end or its first error; what
// counts is that each call ends with an answer.

use fatfs::{Dir, Entry, Error, FileSystem, MemDevice};

type Fs = FileSystem<MemDevice>;

fn field(data: &[u8], from: usize) -> (&[u8], usize) {
    let mut i = from;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        i += 1;
    }
    (&data[from..i], i + 1)
}

fn number(f: &[u8]) -> u64 {
    let mut v: u64 = 0;
    for &c in f {
        v = v.wrapping_mul(10).wrapping_add((c - b'0') as u64);
    }
    v
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

fn unhex(f: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if f == b"." {
        return out;
    }
    let mut i = 0;
    while i + 1 < f.len() {
        out.push(digit(f[i]) * 16 + digit(f[i + 1]));
        i += 2;
    }
    out
}

fn fnv(h: u64, data: &[u8]) -> u64 {
    let mut h = h;
    for &b in data {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

const FNV0: u64 = 0xcbf2_9ce4_8422_2325;

fn hex16(v: u64) -> Vec<u8> {
    let digits = b"0123456789abcdef";
    let mut out = Vec::new();
    let mut k = 16;
    while k > 0 {
        k -= 1;
        out.push(digits[((v >> (4 * k)) & 15) as usize]);
    }
    out
}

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

// Reads the file at `path` from `pos` until `limit` bytes or the end, `chunk` bytes at a time: how many, and their
// digest; None if it does not open.
fn read_path(fs: &Fs, path: &[u8], pos: u64, chunk: u64, limit: u64) -> Option<(u64, u64)> {
    let root = fs.root_dir();
    let mut f = match fs.open_file(&root, path) {
        Ok(f) => f,
        Err(_) => return None,
    };
    f.seek(pos);
    let mut n: u64 = 0;
    let mut h = FNV0;
    while n < limit {
        let want = if limit - n < chunk { limit - n } else { chunk };
        match fs.read(&mut f, want) {
            Ok(b) => {
                if b.len() == 0 {
                    break;
                }
                n += b.len() as u64;
                h = fnv(h, &b);
            }
            Err(_) => break,
        }
    }
    Some((n, h))
}

// Reads the file that the entry names, as read_path does from its start.
fn read_entry(fs: &Fs, e: &Entry, chunk: u64, limit: u64) -> (u64, u64) {
    let mut f = e.to_file();
    let mut n: u64 = 0;
    let mut h = FNV0;
    while n < limit {
        let want = if limit - n < chunk { limit - n } else { chunk };
        match fs.read(&mut f, want) {
            Ok(b) => {
                if b.len() == 0 {
                    break;
                }
                n += b.len() as u64;
                h = fnv(h, &b);
            }
            Err(_) => break,
        }
    }
    (n, h)
}

fn why(e: &Error) -> String {
    match e {
        Error::Io => "io".to_string(),
        Error::Boot(_) => "boot".to_string(),
        Error::Chain(n) => format!("chain {}", n),
        Error::Short(n) => format!("short {}", n),
        Error::Loop(n) => format!("loop {}", n),
        Error::NotFound => "not found".to_string(),
        Error::IsDir => "is a directory".to_string(),
        Error::NotDir => "not a directory".to_string(),
        Error::Full => "full".to_string(),
        Error::RootFull => "root directory full".to_string(),
        Error::Name => "name".to_string(),
        Error::Exists => "exists".to_string(),
        Error::NotEmpty => "not empty".to_string(),
        Error::IntoItself => "into itself".to_string(),
        Error::TooBig => "too big".to_string(),
        Error::SmallTable => "small table".to_string(),
    }
}

fn is_dot(name: &[u8]) -> bool {
    name == b"." || name == b".."
}

struct Tally {
    passed: u64,
    failed: u64,
    planned: u64,
}

impl Tally {
    fn check(&mut self, same: bool, line: u64, what: &str) {
        if same {
            self.passed += 1;
        } else {
            self.failed += 1;
            if self.failed <= 20 {
                println!("line {}: {} differs from the crate", line, what);
            }
        }
    }
}

fn read_file(path: &[u8]) -> Vec<u8> {
    match std::fs::read(std::str::from_utf8(path).unwrap_or("")) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read a file");
            std::process::exit(2);
        }
    }
}

fn open(data: Vec<u8>) -> Result<Fs, Error> {
    FileSystem::new(MemDevice::from_bytes(data))
}

fn check(images: &[u8], answers: &[u8]) -> bool {
    let mut t = Tally { passed: 0, failed: 0, planned: 0 };
    let mut fs: Option<Fs> = None;
    let mut dir_path: Vec<u8> = b"-".to_vec();
    let mut entries: Vec<Entry> = Vec::new();
    let mut index = 0;
    let mut from = 0;
    let mut line = 0;
    while from < answers.len() {
        line += 1;
        let op = answers[from];
        let (_, mut at) = field(answers, from);
        let mut fields: Vec<&[u8]> = Vec::new();
        while at <= answers.len() && at > 0 && answers[at - 1] != b'\n' {
            let (f, next) = field(answers, at);
            fields.push(f);
            at = next;
        }
        from = at;
        if op == b'i' {
            let mut path = images.to_vec();
            path.push(b'/');
            path.extend_from_slice(fields[0]);
            path.extend_from_slice(b".img");
            fs = open(read_file(&path)).ok();
            dir_path = b"-".to_vec();
            continue;
        }
        if op == b't' {
            if fields[0] == b"-" && fs.is_some() {
                // A planned difference: this port decides the kind of FAT as Linux does, so it reads a FAT32 with
                // fewer clusters than FAT16 could have. The image's other answers are then missing.
                t.planned += 1;
                continue;
            }
            let same = match &fs {
                None => fields[0] == b"-",
                Some(fs) => {
                    let (cluster, clusters) = fs.geometry();
                    let free = match fs.stats() {
                        Ok(n) => n,
                        Err(_) => u64::MAX,
                    };
                    fields.len() == 3 && number(fields[0]) == cluster && number(fields[1]) == clusters
                        && number(fields[2]) == free
                }
            };
            t.check(same, line, "a volume's numbers");
            continue;
        }
        let fs = match &fs {
            Some(fs) => fs,
            None => {
                t.check(false, line, "a volume that does not open");
                continue;
            }
        };
        let root = fs.root_dir();
        let path = unhex(fields[0]);
        if op == b'e' {
            if path != dir_path {
                dir_path = path.clone();
                index = 0;
                let d = if path.len() == 0 { Ok(fs.root_dir()) } else { fs.open_dir(&root, &path) };
                entries = match d {
                    Ok(d) => match fs.iter(&d) {
                        Ok(es) => es,
                        Err(_) => Vec::new(),
                    },
                    Err(_) => Vec::new(),
                };
            }
            let same = if index < entries.len() {
                let e = &entries[index];
                e.name() == unhex(fields[1]) && e.short_name() == unhex(fields[2])
                    && (if e.is_dir() { 1 } else { 0 }) == number(fields[3]) && e.len() == number(fields[4])
            } else {
                false
            };
            index += 1;
            t.check(same, line, "an entry");
            continue;
        }
        if op == b'c' {
            let d = if path.len() == 0 { Ok(fs.root_dir()) } else { fs.open_dir(&root, &path) };
            let n = match d {
                Ok(d) => match fs.iter(&d) {
                    Ok(es) => es.len() as u64,
                    Err(_) => u64::MAX,
                },
                Err(_) => u64::MAX,
            };
            t.check(n == number(fields[1]), line, "a directory's count");
            continue;
        }
        if op == b'r' || op == b'p' {
            let got = if op == b'r' {
                read_path(fs, &path, 0, number(fields[1]), u64::MAX)
            } else {
                read_path(fs, &path, number(fields[1]), 3000, number(fields[2]))
            };
            let k = fields.len();
            let same = match got {
                Some((n, h)) => n == number(fields[k - 2]) && hex16(h) == fields[k - 1].to_vec(),
                None => false,
            };
            t.check(same, line, "a read");
            continue;
        }
        if op == b'o' {
            let ok = if fields[1] == b"0" { fs.open_file(&root, &path).is_ok() } else { fs.open_dir(&root, &path).is_ok() };
            t.check(ok == (fields[2] == b"0"), line, "an open");
            continue;
        }
    }
    println!("vector_test: {} answers the same as the crate's, {} not, {} planned differences", t.passed, t.failed,
        t.planned);
    t.failed == 0
}

// The tree, a line per directory and file, depth first; the caller sorts it.
fn list(fs: &Fs, out: &mut Vec<u8>, limit: u64) -> u64 {
    let mut stack: Vec<(Dir, Vec<u8>, u64)> = Vec::new();
    stack.push((fs.root_dir(), Vec::new(), 0));
    let mut seen: u64 = 0;
    while let Some((d, path, depth)) = stack.pop() {
        let es = match fs.iter(&d) {
            Ok(es) => es,
            Err(e) => {
                out.extend_from_slice(b"x ");
                out.extend_from_slice(&path);
                out.extend_from_slice(format!(" {}\n", why(&e)).as_bytes());
                continue;
            }
        };
        for e in &es {
            seen += 1;
            if seen > limit {
                return seen;
            }
            let name = e.name();
            if is_dot(&name) {
                continue;
            }
            let mut full = path.clone();
            full.push(b'/');
            full.extend_from_slice(&name);
            if e.is_dir() {
                out.extend_from_slice(b"d ");
                out.extend_from_slice(&full);
                out.push(b'\n');
                if depth < 40 {
                    stack.push((e.to_dir(), full, depth + 1));
                }
            } else {
                let (n, h) = read_entry(fs, e, 65536, 1 << 24);
                out.extend_from_slice(b"f ");
                out.extend_from_slice(&full);
                out.extend_from_slice(format!(" {} ", n).as_bytes());
                out.extend_from_slice(&hex16(h));
                out.push(b'\n');
            }
        }
    }
    seen
}

fn damage(images: &[u8], rounds: u64) -> bool {
    let names = [&b"fat12"[..], &b"fat16"[..], &b"fat32"[..], &b"fat32-4k"[..], &b"empty32"[..]];
    let mut rnd = Random { state: 99 };
    let mut opened: u64 = 0;
    let mut refused: u64 = 0;
    let mut entries: u64 = 0;
    for name in names.iter() {
        let mut path = images.to_vec();
        path.push(b'/');
        path.extend_from_slice(name);
        path.extend_from_slice(b".img");
        let good = read_file(&path);
        let head = if good.len() < 262144 { good.len() } else { 262144 };
        let mut r = 0;
        while r < rounds {
            r += 1;
            let mut data = good.clone();
            match r % 4 {
                0 => {
                    let k = 1 + rnd.below(8);
                    let mut i = 0;
                    while i < k {
                        let at = rnd.below(head as u64) as usize;
                        data[at] = rnd.next() as u8;
                        i += 1;
                    }
                }
                1 => {
                    let k = 1 + rnd.below(16);
                    let mut i = 0;
                    while i < k {
                        let at = (rnd.below(head as u64 / 4) * 4) as usize;
                        let v = 2 + rnd.below(64) as u32;
                        if at + 4 <= data.len() {
                            data[at] = v as u8;
                            data[at + 1] = (v >> 8) as u8;
                            data[at + 2] = 0;
                            data[at + 3] = 0;
                        }
                        i += 1;
                    }
                }
                2 => {
                    let k = 1 + rnd.below(64);
                    let mut i = 0;
                    while i < k {
                        let at = rnd.below(data.len() as u64) as usize;
                        data[at] = rnd.next() as u8;
                        i += 1;
                    }
                }
                _ => {
                    let keep = rnd.below(data.len() as u64) as usize;
                    data.truncate(keep);
                }
            }
            match open(data) {
                Err(_) => refused += 1,
                Ok(fs) => {
                    opened += 1;
                    let mut out = Vec::new();
                    entries += list(&fs, &mut out, 20000);
                    let _ = fs.stats();
                }
            }
        }
    }
    println!("vector_test: {} damaged images opened and read through, {} refused, {} entries seen", opened, refused,
        entries);
    true
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("vector_test check IMAGES ANSWERS | list IMAGE | open IMAGE PATH | damage IMAGES ROUNDS");
        std::process::exit(2);
    }
    let ok = if args[1] == "check" && args.len() == 4 {
        check(args[2].as_bytes(), &read_file(args[3].as_bytes()))
    } else if args[1] == "list" {
        match open(read_file(args[2].as_bytes())) {
            Ok(fs) => {
                let mut out = Vec::new();
                list(&fs, &mut out, u64::MAX);
                print!("{}", String::from_utf8_lossy(&out));
                true
            }
            Err(_) => {
                println!("the volume does not open");
                false
            }
        }
    } else if args[1] == "open" && args.len() == 4 {
        match open(read_file(args[2].as_bytes())) {
            Ok(fs) => match read_path(&fs, args[3].as_bytes(), 0, 4096, u64::MAX) {
                Some((n, h)) => {
                    println!("{} {}", n, String::from_utf8_lossy(&hex16(h)));
                    true
                }
                None => false,
            },
            Err(_) => false,
        }
    } else if args[1] == "damage" && args.len() == 4 {
        damage(args[2].as_bytes(), number(args[3].as_bytes()))
    } else {
        false
    };
    if !ok {
        std::process::exit(1);
    }
}
