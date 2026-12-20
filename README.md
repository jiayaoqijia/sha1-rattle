<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">sha1-rattle</h1>

<p align="center">
  <strong>SHA-1 for old protocols and formats, proved equal to FIPS 180-4</strong>
  <br />
  The Rust crate <a href="https://github.com/RustCrypto/hashes/tree/master/sha1"><code>sha1</code></a> of RustCrypto, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20sha1%200.11.0-26%2C140%20cases-blue" alt="tested against sha1 0.11.0: 26,140 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/SHA--1-broken%2C%20legacy%20use%20only-red" alt="SHA-1: broken, legacy use only" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/RustCrypto/hashes/tree/master/sha1"><img src="https://img.shields.io/badge/port%20of-sha1-dea584?logo=rust&amp;logoColor=white" alt="port of: sha1" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!CAUTION]
> **SHA-1 is broken. Don't use it for security.** An attacker with moderate means can make two messages with the same
> digest, even with [two beginnings of their choice](https://sha-mbles.github.io/). So a SHA-1 digest doesn't show that
> a file or a signed text is the one you think. Use SHA-256, SHA-3 or BLAKE3 instead. If a format forces you to check
> SHA-1 digests of data from strangers, use one that detects the known attacks, such as the Rust crate
> [`sha1-checked`](https://crates.io/crates/sha1-checked). The proofs here say that the code computes SHA-1, and not
> that SHA-1 is safe. [One of them](sha1/proofs/Collision.antt) shows two different messages with the same digest.

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

Old formats still need SHA-1: the names of git objects, some checksum files, the handshake of WebSocket, UUIDs of
version 5. This library computes it with the interface of the Rust crate, so the message may come at once or in pieces.

```rust
use sha1::{Digest, Sha1};

// The name of a git object that holds the text `hello`
let mut hasher = Sha1::new();
hasher.update(b"blob 5\0");
hasher.update("hello");
let name: [u8; 20] = hasher.finalize();
assert!(name[..4] == [0xb6, 0xfc, 0x4c, 0x62]);

// The same at once
assert!(Sha1::digest(b"blob 5\0hello") == name);
```

| Claim | Basis |
|:--|:--|
| The digest is the one that [FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) defines, for every message of whole bytes below 2^64 bits and every way to cut it into pieces | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| It gives the same results as the Rust crate, in 26,140 cases, and 8 published digests | **Tested** |
| It takes 14 to 19 % less time than the Rust crate, on a processor without SHA instructions | **Measured**, on one machine |
| It is as fast as the Rust crate on a processor with SHA instructions | **No**: the crate uses them, and this library doesn't |
| It is safe to use SHA-1 | **No**, see above |
| The time of a call doesn't depend on the message | **No claim** |

**Related work.** [HACL*](https://github.com/hacl-star/hacl-star/blob/f557259007db9933442dde10aa995c1b00bd3446/specs/Spec.SHA1.fst)
has a verified SHA-1 in C, with a specification in F* that follows the same standard, and it also takes a message in
pieces. [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs/blob/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/digest/src/legacy/sha1.rt)
has a SHA-1 in Rattle that is tested with known answers and built without proofs. This one has the interface of the Rust
crate, and proofs that its digests are those of the standard. The parts that SHA-1 shares with SHA-256 come from
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), by the same author.

## Features

- **The interface of `sha1` 0.11.0**: `new`, `update`, `chain_update`, `finalize`, `finalize_reset`, `reset`, `digest`
  and the others of the trait `Digest`, with the same names.
- **Proved from a short definition** that has the section numbers of the standard, and that the proof checker runs on
  the examples of NIST.
- **The compression function** by itself, `block_api::compress`, also proved.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/sha1-rattle.git
cd sha1-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/sha1.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/sha1.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "sha1_rattle")
local_path_override(module_name = "sha1_rattle", path = "../sha1-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@sha1_rattle//sha1",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of SHA-1 on numbers and lists of bytes, [`sha1/specs/Fips.antt`](sha1/specs/Fips.antt). It has about a
hundred lines, with the section of FIPS 180-4 next to each part. These are its main ones:

```
-- 6.1.2, step 1: the words of a block
schedule (suc t) m = schedule t m ++ [ cond (ltb t 16) (word_at m t) (expand (schedule t m) t) ]

-- Steps 2 and 3: a round
round g k w (a ∷ b ∷ c ∷ d ∷ e ∷ []) = [ (rotl 5 a + g b c d + e + k + w) % 2 ^ 32, a, rotl 30 b, c, d ]

-- Step 4
compress hash m = sums (rounds 80 (schedule 80 m) hash) hash

hash start bytes (suc n) = compress (hash start bytes n) (block bytes n)

sha1 message = bytes_of (hash h0 (pad message) (length (pad message) / 64))
```

The proof checker computes [three digests](sha1/proofs/Examples.antt) from this definition, without any of the code:
those of NIST's two examples, and that of the empty message. It also checks that the four constants are the square roots
of 2, 3, 5 and 10, that the padding ends at a whole block, and that fewer zeros wouldn't do.

```mermaid
flowchart LR
    src["<b>sha1/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>sha1/specs</b><br/>FIPS 180-4 as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>sha1/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

A contract sees a hasher by the message that it has got: `after message` is the hasher after that message, in whatever
pieces it came.

| Function | Promise |
|:--|:--|
| `new`, `default`, `reset` | The hasher is `after []` |
| `update`, `chain_update` | From `after message` it becomes `after (message ++ bytes)` |
| `new_with_prefix` | The hasher is `after bytes` |
| `finalize`, `finalize_into` | From `after message` they give `sha1 message` |
| `finalize_reset`, `finalize_into_reset` | The same, and the hasher is `after []` again |
| `digest` | It gives `sha1 bytes` |
| `clone` | The same hasher |
| `output_size` | 20 |
| `block_api::compress` | The hash value after these blocks, [`compress_all`](sha1/specs/Fips.antt) |

The standard has no digest for messages of 2^64 bits and more. For those, this library takes the length modulo 2^64, as
the Rust crate does in a release build, and the contracts say so.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. Compare [`Fips.antt`](sha1/specs/Fips.antt) with the standard, and read the contracts of the functions that you
  use.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

**The proofs say nothing about time.** The source has no branch and no table that depends on the bytes of the message,
only on its length. But no proof covers that, and the compiler behind Rattle, rustc, can add branches that the source
lacks. So don't count on it for a secret message, as in HMAC. The hasher isn't overwritten when it goes away either. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 325 | 211 | 1,528 |

The largest part is on the message schedule: that vectors of four words, two formulas and a byte order give the same 80
words as the standard's one formula.

## Design

```mermaid
flowchart LR
    msg["pieces of<br/>the message"] --> buf["<b>buffer</b><br/>up to 63 bytes"]
    msg --> block["block<br/>64 bytes"]
    buf -- "when full" --> block
    buf -- "at the end" --> pad["<b>padding</b><br/>0x80, zeros, length"]
    pad --> block
    block --> sched["<b>schedule</b><br/>80 words, 4 at a time"]
    sched --> rounds["<b>rounds</b><br/>4 times 20"]
    state["hash value<br/>5 words"] --> rounds
    rounds --> state
    state --> out["digest<br/>20 bytes"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class buf,pad,sched,rounds step
    class out done
```

Each word of the schedule needs the one three places before it, so four at a time don't work at once. For the words 16
to 31, the code computes three of a vector, and mends the fourth. From word 32 on it uses a formula that looks back at
least six places: `W[t] = ROTL2(W[t-6] ^ W[t-16] ^ W[t-28] ^ W[t-32])`. A lemma shows that it gives the same words.
Both ideas are old, and not ours.

The schedule writes all 80 words with their constants to the stack, and the rounds read them from there. The rounds
don't move the five variables. Each round names them in another order, and after five rounds they are back in place.

## API

| Part | Available |
|:--|:--|
| `Digest` | `new`, `new_with_prefix`, `update`, `chain_update`, `finalize`, `finalize_into`, `finalize_reset`, `finalize_into_reset`, `reset`, `output_size`, `digest` |
| `Sha1` | `Digest`, `Default`, `Clone`, `Debug` |
| `block_api` | `compress` |
| Not in the Rust crate | `Digest::update_bytes`, which takes a `&[u8]` only |

As in the crate, the methods come from the trait, so your code has to `use sha1::Digest`.

### What is missing

- The backend for SHA-NI, since Rattle's library doesn't have these instructions yet.
- The other traits of the crate `digest`: `DynDigest`, `FixedOutput`, `Update`, `Reset`, the one for HMAC, and the
  object identifier.
- `SerializableState`, and the types of `block_api` other than the function.
- The feature `zeroize`, which overwrites a hasher when it goes away.
- A `no_std` build.

### What differs

- A digest is a `[u8; 20]`. In the crate it is an `Array<u8, U20>` of the crate `hybrid-array`. Code that uses
  `&digest[..]` works with both.
- `Digest` is a trait of this library, so another library's hash function can't be put in its place.

## Use it with an AI model

[`skills/sha1-rattle`](skills/sha1-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model when not to use SHA-1, how to add the library to a project,
what each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/sha1-rattle
/plugin install sha1-rattle@sha1-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/sha1-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that computes the name of a git tree from its entries, and prove which bytes are hashed.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`sha1/src`](sha1/src) | The code, with its contracts |
| [`sha1/specs`](sha1/specs) | FIPS 180-4 as a definition, and the words of the contracts |
| [`sha1/proofs`](sha1/proofs) | The proofs |
| [`example`](example) | A small program with contracts and their proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes 26,140 cases, and compares each with what the Rust crate 0.11.0 gives. A quarter of them
hash a message at once. A quarter hash it three times by the same hasher, in up to eight random pieces, with copies of
the hasher that go on in another way. A quarter use pieces of one length from 1 to 130 bytes, and a quarter use
`block_api::compress` from a random state. The lengths are all from 0 to 1,100, some around 64 KiB and 1 MiB, 3,000,001
and 200 random ones. The bytes are random, all 0, all 255, all high or counting up.

The same program checks eight published digests: NIST's two examples, the empty message, two sentences and 16 MiB of
pseudorandom bytes from the Rust crate's own tests, and a million letters and 640 digits from
[RFC 3174](https://www.rfc-editor.org/rfc/rfc3174). NIST's larger files of test vectors (CAVP) weren't used. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-seven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `chain_update` adds the data twice
- `new_with_prefix` forgets the prefix
- `finalize_into_reset` gives the digest of the empty message
- a digit of the initial hash value is wrong
- the message starts as one byte long
- 56 bytes that are left get one block and not two
- the padding starts with 0x01 and not with 0x80
- the length is in bytes and not in bits
- the length has its lowest byte first, as in MD5
- the length stands 8 bytes too early
- only the low 32 bits of a piece's length count
- a buffer that just gets full waits for the next piece
- a full buffer isn't hashed
- the bytes that filled the buffer are hashed again
- the bytes after the last block are lost
- `finalize_reset` doesn't reset
- `reset` keeps the count
- a clone has an empty buffer
- the digest has the lowest byte of each word first
- `output_size` is that of SHA-256
- each step hashes the first block of the bytes
- each step hashes the first block of the list
- `Ch` lacks the complement
- `Parity` has an "or"
- `Maj` lacks a term
- `a` is rotated by 6
- `b` is rotated by 31
- two rounds use the same word
- the rounds 40 to 59 use `Parity`
- the last hash value isn't added to `e`
- a digit of the third constant is wrong
- the constant changes after 24 rounds
- one word of each vector is read with the lowest byte first
- the first words of the schedule aren't rotated, as in SHA-0
- the fourth word of a vector lacks the first
- the later words are rotated by 1
- a later word uses its neighbour

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

The lower the better. `Rust` is `sha1` 0.11.0, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the last
column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| A message of 0 bytes | 110.8 ns | 135.3 ns | 135.6 ns |
| A message of 16 bytes | 112.6 ns | 131.6 ns | 136.6 ns |
| A message of 64 bytes | 208.4 ns | 255.0 ns | 257.1 ns |
| A message of 256 bytes | 498.0 ns | 594.9 ns | 598.8 ns |
| A message of 1,024 bytes | 1,680.7 ns | 1,968.8 ns | 1,976.2 ns |
| A message of 16,384 bytes | 24.9 µs | 28.9 µs | 29.0 µs |
| A message of 1,048,576 bytes | 1.584 ms | 1.849 ms | 1.857 ms |
| `update` with 13 bytes | 23.7 ns | 29.2 ns | 29.4 ns |
| `update` with 100 bytes | 160.2 ns | 196.8 ns | 197.4 ns |
| `finalize_reset` after 20 bytes | 111.7 ns | 130.4 ns | 131.9 ns |

For long messages, that is 0.66 GB/s here and 0.57 GB/s in Rust.

> [!IMPORTANT]
> **This machine has no SHA instructions.** Most newer processors have them (SHA-NI). There the Rust crate finds and
> uses them, and should be much faster than this library, which doesn't. That wasn't measured.

These are the best of 9 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### What should I use instead of SHA-1?

SHA-256 if you have no reason for another. [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) has it in
Rattle, with proofs. For passwords, use neither: take a function made for them, such as Argon2.

### Is SHA-1 still fine for anything?

For formats that can't change and where nobody gains from a collision, such as finding changed files by accident or
reading an old protocol. Nobody has published a way to find a message for a given digest, so HMAC with SHA-1 isn't
broken. But NIST [retires SHA-1 by the end of 2030](https://www.nist.gov/news-events/news/2022/12/nist-retires-sha-1-cryptographic-algorithm),
so new designs shouldn't use it at all.

### Does the proof protect me from collisions?

No. It says that the function is SHA-1, with all its faults. `sha1 a ≡ sha1 b` doesn't give `a ≡ b`, and
[`Collision.antt`](sha1/proofs/Collision.antt) has a proof of that: two messages that differ and have the same digest.
They are the beginnings of two [well-known files](https://shattered.io/).

### Can it detect an attack, as `sha1-checked` does?

No. It gives the digest of the standard for every message. Git, too, uses a SHA-1 that detects the known attacks.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `sha1` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //sha1:sha1.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

SHA-1 is broken, and that is no bug of this library. Nobody has audited this code. If you think
that you have found a security bug in it, please report it
[privately](https://github.com/jiayaoqijia/sha1-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

sha1-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`sha1`](https://github.com/RustCrypto/hashes/tree/master/sha1) and
[`digest`](https://github.com/RustCrypto/traits/tree/master/digest) by the RustCrypto developers, which are under the
MIT or Apache-2.0 license, as you choose. None of them has a part in this port. The buffer, the padding and their proofs
come from the SHA-256 of openssl-rattle. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
