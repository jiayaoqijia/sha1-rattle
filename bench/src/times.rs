// Copyright 2026 The sha1-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hash function. This file also compiles against the Rust crate `sha1`, with which it compares: see
// README.md.

use sha1::{Digest, Sha1};
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..9 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let data = black_box(vec![7u8; 1 << 20]);

    println!("digest of one message");
    for (name, len, rounds) in [
        ("  0 bytes", 0, 100_000),
        ("  16 bytes", 16, 100_000),
        ("  64 bytes", 64, 100_000),
        ("  256 bytes", 256, 50_000),
        ("  1024 bytes", 1024, 10_000),
        ("  16384 bytes", 16384, 1_000),
        ("  1048576 bytes", 1 << 20, 10),
    ] {
        time!(name, rounds, {
            black_box(Sha1::digest(black_box(&data[..len])));
        });
    }
    let mut hasher = Sha1::new();
    time!("update with 13 bytes", 500_000, {
        hasher.update(black_box(&data[..13]));
    });
    time!("update with 100 bytes", 200_000, {
        hasher.update(black_box(&data[..100]));
    });
    time!("finalize_reset after 20 bytes", 100_000, {
        hasher.update(black_box(&data[..20]));
        black_box(hasher.finalize_reset());
    });
}
