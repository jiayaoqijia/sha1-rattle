# Security

**SHA-1 is broken.** Two messages with the same digest can be made, and the proofs here don't change that. Use SHA-256,
SHA-3 or BLAKE3 for anything that has to resist an attacker.

**Don't use this library in production.** It is a research project, nobody has audited it, and only the newest commit on
`main` gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/sha1-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract, or a digest that FIPS 180-4 doesn't give.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report:

- Collisions of SHA-1. The library doesn't detect them.
- The proofs say nothing about time, memory use or timing attacks. The compiler behind Rattle, rustc, can add branches
  that the source lacks.
- Bytes of the message stay in memory after a hasher goes away.
- A program can end because it has no stack or heap left.

[RustSec](https://rustsec.org) lists no advisory for the Rust crate `sha1` (looked up on 2026-12-20).

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).
