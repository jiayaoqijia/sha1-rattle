# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## openssl-rattle

By the same author, under the GNU General Public License, version 3.
[Its SHA-256](https://github.com/jiayaoqijia/openssl-rattle/tree/main/crypto/sha256) has the same padding and the same
buffer, so these files are adapted from it, and have its copyright line:

| Files | Follow |
|:--|:--|
| `sha1/specs/Fips.antt`, `sha1/specs/Internal.antt` | The form of the definition, the padding and the words of the contracts in `crypto/sha256/specs` |
| `sha1/src/hasher.rt` | The buffer and the padding in `crypto/sha256/src` |
| `sha1/proofs/Chain.antt`, `sha1/proofs/Update.antt`, `sha1/proofs/Final.antt`, `sha1/proofs/Lib.antt`, `sha1/proofs/Invariants.antt` | The proofs on these in `crypto/sha256/proofs` |

## OpenSSL

Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE). The buffer in
`sha1/src/hasher.rt` comes from openssl-rattle, where its structure follows `include/crypto/md32_common.h`. It is a
modified port, and says so at its top. No other file here follows one of OpenSSL's.

## The Rust crates `sha1` and `digest`

By the RustCrypto developers, under the [MIT](licenses/sha1/LICENSE-MIT) or
[Apache-2.0](licenses/sha1/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `sha1/src/digest.rt` | The names and signatures of the trait `Digest` in `digest` 0.11.3 |
| `sha1/src/hasher.rt`, `sha1/src/block_api.rt` | The names and signatures of `Sha1` and `block_api::compress` in `sha1` 0.11.0 |
| `tests/vector_test/src/published.rs` | Four known answers of the tests of `sha1`, and the test with 16 MiB |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Standards

`sha1/specs/Fips.antt` was written from [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final), which is in the
public domain in the United States. `tests/vector_test/src/published.rs` has two messages and digests of
[RFC 3174](https://www.rfc-editor.org/rfc/rfc3174), section 7.3.

## The collision

The two messages in `sha1/proofs/Collision.antt` are the first 320 bytes of the two files of
[SHAttered](https://shattered.io/), by Marc Stevens, Elie Bursztein, Pierre Karpman, Ange Albertini and Yarik Markov.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
