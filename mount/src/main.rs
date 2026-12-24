// Copyright 2026 The fatfs-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Serves a FAT volume to the kernel, so that it can be mounted:
//
//     mount IMAGE [UID GID]
//
// IMAGE is a file or a block device. Standard input is the kernel's end of the mount, /dev/fuse, which
// mount/fatfs-mount opens and mounts. The server ends when the volume is unmounted, after it made everything durable.

mod server;
mod wire;

use fatfs::{FileDevice, FileSystem};
use server::Server;
use std::io::{Read, Write};
use std::os::fd::AsFd;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 && args.len() != 4 {
        eprintln!("mount IMAGE [UID GID]");
        std::process::exit(2);
    }
    let dev = match FileDevice::open(&args[1]) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{}: {}", args[1], e);
            std::process::exit(1);
        }
    };
    let fs = match FileSystem::new(dev) {
        Ok(fs) => fs,
        Err(e) => {
            eprintln!("{}: no FAT volume: {:?}", args[1], e);
            std::process::exit(1);
        }
    };
    let uid: u64 = if args.len() == 4 { args[2].parse().unwrap_or(0) } else { 0 };
    let gid: u64 = if args.len() == 4 { args[3].parse().unwrap_or(0) } else { 0 };
    let mut server = Server::new(fs, uid, gid);
    let mut kernel = std::fs::File::from(std::io::stdin().as_fd().try_clone_to_owned().unwrap());
    let mut buf = vec![0u8; 270336];
    loop {
        // One read is one request, and one write its answer. An error here means that the volume was unmounted.
        let n = match kernel.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                if e.raw_os_error() == Some(4) || e.raw_os_error() == Some(2) {
                    continue;
                }
                break;
            }
        };
        if let Some(answer) = server.reply(&buf[..n]) {
            let _ = kernel.write(&answer);
        }
    }
    if server.flush().is_err() {
        eprintln!("the last changes may not be on the disk");
        std::process::exit(1);
    }
}
