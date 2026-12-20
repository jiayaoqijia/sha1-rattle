// Copyright 2026 The sha1-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Digests that others published.

use sha1::{Digest, Sha1};

/// Messages, and their digests in hexadecimal
const KNOWN: [(&str, &str); 5] = [
    // The two messages of NIST's examples for FIPS 180, with 24 and 448 bits
    ("abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
    ("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq", "84983e441c3bd26ebaae4aa1f95129e5e54670f1"),
    // The two others of the Rust crate's tests/data/sha1_kat.blb
    ("The quick brown fox jumps over the lazy dog", "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"),
    ("The quick brown fox jumps over the lazy cog", "de9f2c7fd25e1b3afad3e85a0bd17d9b100db4b3"),
    ("", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
];

fn hex(bytes: &[u8]) -> String {
    let digits = b"0123456789abcdef";
    let mut out = String::new();
    for &byte in bytes {
        out.push(digits[(byte >> 4) as usize] as char);
        out.push(digits[(byte & 15) as usize] as char);
    }
    out
}

fn same(what: &str, digest: &[u8], wanted: &str) -> usize {
    if hex(digest) == wanted {
        0
    } else {
        println!("wrong: {}", what);
        1
    }
}

/// How many are wrong, of how many
pub fn check() -> (usize, usize) {
    let mut wrong = 0;
    for (message, digest) in KNOWN {
        wrong += same(message, &Sha1::digest(message)[..], digest);
    }

    // A million times the letter a (RFC 3174, section 7.3, TEST3)
    let mut hasher = Sha1::new();
    for _ in 0..1000 {
        hasher.update([b'a'; 1000]);
    }
    wrong += same("a million letters", &hasher.finalize()[..], "34aa973cd4c4daa4f61eeb2bdbad27316534016f");

    // 640 digits (RFC 3174, section 7.3, TEST4)
    let mut hasher = Sha1::new();
    for _ in 0..10 {
        hasher.update("0123456701234567012345670123456701234567012345670123456701234567");
    }
    wrong += same("digits", &hasher.finalize()[..], "dea356a2cddd90c7a7ecedc5ebb563934f460452");

    // 16 MiB of pseudorandom bytes, with the byte 42 after each 1024 (the Rust crate's tests/mod.rs, `sha1_rand`)
    let mut hasher = Sha1::new();
    let (mut x, mut y, mut z, mut w) = (0x0787_3b4au32, 0xfaab_8ffeu32, 0x1745_980fu32, 0xb0ad_b4f3u32);
    let mut buffer = [0u8; 1024];
    for _ in 0..16 * 1024 {
        for chunk in buffer.chunks_exact_mut(4) {
            let t = x ^ (x << 11);
            x = y;
            y = z;
            z = w;
            w = w ^ (w >> 19) ^ (t ^ (t >> 8));
            chunk.copy_from_slice(&w.to_le_bytes());
        }
        hasher.update(&buffer);
        hasher.update([42]);
    }
    wrong += same("16 MiB", &hasher.finalize()[..], "7e565a25a8b123e9881addbcedcd927b23377a78");
    (wrong, KNOWN.len() + 3)
}
