# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`Sha1` gives the digest that FIPS 180-4 defines**, as [`sha1/specs/Fips.antt`](sha1/specs/Fips.antt) writes it down.
This holds for every message of whole bytes, every way to cut it into pieces, and every order of the calls, with copies
and after a reset. The contracts are in [`sha1/src/digest.rt`](sha1/src/digest.rt), and
[`sha1/src/hasher.rt`](sha1/src/hasher.rt) says what they mean for SHA-1.

The standard has no digest for messages of 2^64 bits and more. The definition here goes on with the length modulo 2^64,
so the contracts hold for those too, but then they say nothing about the standard.

**`block_api::compress` gives the hash value after the blocks**, from every hash value.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is SHA-1 secure? | No. [Collisions](https://sha-mbles.github.io/) can be made, and [one is proved here](sha1/proofs/Collision.antt). The proofs are about the standard and not about security |
| Does the time depend on the message? | Nothing is claimed. The source has no branch or table that depends on the bytes, but no proof covers that, and rustc can add branches that the source lacks |
| Does anything of a message stay in memory? | Yes, it may. Nothing is overwritten when a hasher goes away |
| What does `{:?}` print? | Tested to be the same as in the Rust crate. It shows nothing of the message |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 26,140 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of SHA-1.** It is about a hundred lines, with the section numbers of FIPS 180-4. If it copied the
  standard wrongly, the code would compute something else, and the proofs would hold. Against that, the proof checker
  computes three known digests from it, in [`sha1/proofs/Examples.antt`](sha1/proofs/Examples.antt), and the vector
  test compares the code with the Rust crate and with published digests.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
