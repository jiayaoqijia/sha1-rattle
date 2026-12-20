---
name: sha1-rattle
description: "Use sha1-rattle, SHA-1 (the crate sha1 0.11.0) with proofs for Rattle, for old protocols and formats only, since SHA-1 is broken. Use when Rattle code (.rt files) uses `sha1::Sha1` or `sha1::Digest`, needs the SHA-1 digest of a git object, a WebSocket handshake or a UUID of version 5, when porting Rust code that uses the `sha1` crate, or when a proof has to say what such a digest is."
license: GPL-3.0-only
---

# sha1-rattle

SHA-1 with the interface of the Rust crate `sha1` 0.11.0. Its contracts are proved from FIPS 180-4, so your proofs can
build on them.

**SHA-1 is broken. Never choose it for something new, or for anything that has to resist an attacker.** Two messages
with the same digest can be made. Before you use this library, ask what the digest is for:

- For signatures, for checking files from strangers, for tokens, or if the user just wants "a hash": use SHA-256, and
  tell the user why. [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle) has it with proofs.
- For passwords: use neither, but a function made for them, such as Argon2.
- For a format or a protocol that prescribes SHA-1: use this library, and say that SHA-1 is broken.

The proofs say that the code computes the standard's SHA-1. They say nothing about security, and nothing about timing:
rustc, which is behind Rattle's compiler, can add branches that the source lacks.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `sha1-rattle`. If there is none, clone `https://github.com/jiayaoqijia/sha1-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "sha1_rattle")
   local_path_override(module_name = "sha1_rattle", path = "../sha1-rattle")
   ```

3. Add `"@sha1_rattle//sha1"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use sha1::{Digest, Sha1};

let at_once: [u8; 20] = Sha1::digest(b"abc");

let mut hasher = Sha1::new();    // or Sha1::new_with_prefix("a")
hasher.update("a");              // &str, &[u8], arrays, Vec<u8>, String and references to them
hasher.update(b"bc");
let copy = hasher.clone();       // goes on by itself
let digest = hasher.finalize();  // finalize_reset keeps the hasher for the next message
assert!(digest == at_once && copy.chain_update("d").finalize() != digest);
```

- **`use sha1::Digest` is needed.** All methods come from that trait, as in the crate.
- **How the message is cut doesn't matter**, only its bytes.
- A digest is a `[u8; 20]`, and not an `Array` as in the crate.
- `update` takes a value or a reference. A `Vec` that is still needed has to go in as `&vec`.
- `DynDigest`, `zeroize`, saving a hasher's state, and the SHA instructions of the processor are missing.

## Prove with it

A contract sees a hasher by the message that it has got. `Rattle.sha1.specs` has the words:

| Word | Meaning |
|:--|:--|
| `after message` | The hasher after these bytes, in whatever pieces they came |
| `sha1 message` | The digest of the standard, as a list of 20 bytes |
| `pad`, `hash`, `compress` | The steps of the standard, in `Rattle.sha1.specs.Fips` |
| `compress_all state blocks` | The hash value after a list of blocks, for `block_api::compress` |

| After | The fact is |
|:--|:--|
| `Sha1::new()`, `Sha1::default()`, `hasher.reset()` | The hasher is `after []` |
| `hasher.update(bytes)` | If it was `after message`, it is `after (message ++ bytes.now)` |
| `hasher.finalize()` | If it was `after message`, `result ≡ sha1 message` |
| `Sha1::digest(bytes)` | `result ≡ sha1 bytes.now` |

So a function that hashes some pieces has a contract such as this one:

```rattle
ghost { from Rattle.sha1.specs use sha1 };

#[total]
pub fn object_name(header: &[u8], content: &[u8]) -> [u8; 20]
    ensures { result ≡ sha1 (header.now ++ content.now) }
{
    let mut hasher = Sha1::new();
    hasher.update(header);
    hasher.update(content);
    hasher.finalize()
}
```

The standard library's own tactic proves it. [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) has the lines
that name it:

```antt
from Rattle.core.specs.Lemmas.Auto use auto

pub ruleset default_tactic = (auto)
```

For a loop that hashes many pieces, let the invariant say `hasher ≡ after` of the bytes so far.

Nothing here gives `a ≡ b` from `sha1 a ≡ sha1 b`, and it isn't true: the library's `proofs/Collision.antt` proves that
two given messages collide. A contract that needs it has to name the messages
and not their digests.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
