<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bls12_381-rattle</h1>

<p align="center">
  <strong>The curve BLS12-381 and its signatures: proved never to panic, and tested to be right</strong>
  <br />
  Written in the Rust dialect of <a href="https://github.com/anthropics/rattle">Rattle</a>, so Cargo builds the same
  sources, without a proof
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proved-never%20panics%2C%20always%20ends-brightgreen" alt="proved: never panics, always ends" /></a>
  <a href="#what-is-proved"><img src="https://img.shields.io/badge/proved-field%20arithmetic-brightgreen" alt="proved: field arithmetic" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/curve%2C%20pairing%2C%20signatures-tested%2C%20not%20proved-yellow" alt="curve, pairing, signatures: tested, not proved" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/secret%20keys-not%20constant%20time-red" alt="secret keys: not constant time" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/also%20builds%20with-Cargo-dea584?logo=rust&amp;logoColor=white" alt="also builds with: Cargo" />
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

> [!IMPORTANT]
> **What is proved, and what isn't.** Every function here is proved to have no undefined behaviour, never to panic and
> always to end. The arithmetic of the two fields and of the quadratic extension is proved to give the right numbers.
> **That the curve, the pairing, the hash and the signatures give the right results is tested with official vectors, and
> not proved.** Nothing runs in constant time, so **don't use this library with real secret keys**. It is a research
> project, nobody has audited it, and it isn't ready for production.

BLS signatures can be added up: one signature of 96 bytes stands for those of thousands of signers, and one check with
two pairings covers them all. Ethereum's validators sign this way. Such a check reads bytes from strangers, so it must
not stop on any of them, and here that is proved. It can still give a wrong answer, and only tests speak against that.

```rust
use bls12_381::{SecretKey, Signature, fast_aggregate_verify, verify};

let toy = SecretKey::from_bytes(&[1; 32])?;             // for tests: it doesn't sign in constant time
let other = SecretKey::from_bytes(&[2; 32])?;
let (first, second) = (toy.sign(b"hello"), other.sign(b"hello"));

assert!(verify(&toy.public_key(), b"hello", &first.to_bytes()));

let both = Signature::aggregate(&[first, second]).to_bytes();
assert!(fast_aggregate_verify(&[toy.public_key(), other.public_key()], b"hello", &both));
```

| Claim | Basis |
|:--|:--|
| No function has undefined behaviour or panics, and each one ends, whatever its input | **Proved** |
| Addition, subtraction, multiplication and conversion in the base field and in the scalar field, and addition, subtraction, multiplication and squaring in the quadratic extension, give the right numbers, for elements whose limbs are below the prime. That all elements are is [read, not proved](SOUNDNESS.md) | **Proved** |
| Curve points, pairings, hashing to the curve, signatures, aggregates and batches are right | **Tested**: 118 official vectors, and 1,140 cases with the answers of `blst` and `bls12_381` |
| Verifying one signature takes 2.5 ms, where `blst` takes 1.4 ms | **Measured**, on one machine |
| It is safe for secret keys | **No claim**. Time and memory accesses depend on the key |
| What Cargo builds is proved | **No claim**. The proofs are about what Bazel builds |

**Related work.** Others have this curve in Rattle too:

- [eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle), a consensus core for Ethereum, is where this code
  comes from. The proofs about the fields are new here.
- [evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/curves) has the
  precompiled contracts of EIP-2537 in a crate of its own, also tested and not proved.
- [Rattle-Solana-Client](https://github.com/RattleSolana/Rattle-Solana-Client/blob/3527d4f10bc48b5024f413d5d74911910d9c6e9a/lib/Crypto/Bls12381.rt)
  has the curve, its pairing and signatures for Solana.

## Features

- **Both groups**: points in compressed form, sums, multiples, sums of many multiples, and checks that a point is in its
  subgroup.
- **Pairings**: products of them, with one final power for all, and prepared points of G2.
- **Hashing to G2** as in RFC 9380, with any tag.
- **Signatures** of the IETF draft, with public keys in G1: single ones, aggregates over one or many messages, and
  batches of unrelated ones. The two extra functions that Ethereum adds are there too.
- **Proved never to panic** on any input, with [field arithmetic proved to be right](#what-is-proved).
- **Two build systems for one source.** The code is in Rattle's Rust dialect, so `cargo build` and `cargo test` work
  with stable Rust as well. What Cargo builds carries no proof.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. With only Rust 1.93 or newer, leave out this step and
every `bazel` command below. The rest works without Rattle, and checks no proofs.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/bls12_381-rattle.git
cd bls12_381-rattle
bazel build //...
bazel run //example

# The official test vectors
tests/get_vectors.sh
bazel run //tests/vector_test -- $PWD/tests/vectors/bls $PWD/tests/vectors/crypto/tests/bls

# More cases, with the answers of the Rust crates blst and bls12_381
cargo run --release --manifest-path tests/oracle/Cargo.toml -- tests/vectors/oracle
bazel run //tests/vector_test -- $PWD/tests/vectors/oracle

# The same sources with stable Rust, and without proofs
VECTORS=$PWD/tests/vectors cargo test --release
cargo run --release -p example
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
repository's own proofs take about three minutes more.

### In your own project

With Bazel, add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bls12_381_rattle")
local_path_override(module_name = "bls12_381_rattle", path = "../bls12_381-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bls12_381_rattle//bls12_381",
    ],
)
```

With Cargo, where nothing is proved: `bls12_381 = { path = "../bls12_381-rattle/bls12_381" }`.

## Formal verification

`bazel build` checks a proof for every function, and makes no executable if one fails. There are two kinds of claims.

**All code** is under `#![total]` in [`bls12_381/src/total.rt`](bls12_381/src/total.rt), the root that Bazel builds
from. So each index is shown to be in bounds, each sum, shift and division to be fine, and each loop to end. These
claims say nothing about results.

**The fields** have contracts. These are in traits of a Rattle file,
[`bls12_381/src/laws.rt`](bls12_381/src/laws.rt), because the code itself is plain Rust with no room for them. Their
`impl`s in `fp.rs`, `fr.rs`, `fp2.rs` and `limbs.rs` have to meet them. For the product in the base field, that reads:

```
fn mul(a: &Fp, b: &Fp) -> Fp
    ensures {
        specs.Reduced a.now →
        specs.Reduced result × specs.Same (specs.number result) (specs.number a.now * specs.number b.now)
    };
```

An element is held as six limbs in Montgomery form, and [`specs/Lib.antt`](bls12_381/specs/Lib.antt) says which number
that is. `Reduced` says that the limbs are below the prime, and `Same` that two numbers are the same modulo it:

```
value [] = 0
value (limb ∷ rest) = limb + 18446744073709551616 * value rest

number a = value a.field-0 * unradix-p % p      -- unradix-p is the inverse of 2^384
Reduced a = value a.field-0 < p
Same m n = m % p ≡ n % p
```

```mermaid
flowchart LR
    src["<b>bls12_381/src/*.rs</b><br/>plain Rust"] --> rattle["<b>rattle</b><br/>the compiler"]
    laws["<b>src/laws.rt</b><br/>contracts of the fields"] --> rattle
    src -- "the same files" --> cargo["<b>cargo</b><br/>an executable without a proof"]
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    classDef plain fill:#fff3bf,stroke:#e67700,color:#1b1b1b
    class exe good
    class stop bad
    class cargo plain
```

### What is proved

| Part | Promise |
|:--|:--|
| Everything in `bls12_381` and `hashes` | No undefined behaviour, no panic, and it ends, whatever the input |
| `Rows`: a limb times a row of limbs, plus a row | The exact number, with no carry lost |
| `FpLimbs::sum_of_products`, Montgomery's multiplication | The sum of up to eight products, modulo the prime and below it, if the sum isn't too large |
| `FpLaws`: `add`, `sub`, `mul`, `from_limbs`, `to_limbs` | The right number modulo the prime of 381 bits, and limbs below it |
| `FrLaws`: the same for scalars | The right number modulo the order of the groups |
| `Fp2Laws`: `add`, `sub`, `mul`, `square` | The right pair of numbers, where `u * u` is minus one |

[`example/shares`](example/shares) has a function of its own that builds on these contracts.

### What is not proved

Everything else about results: inversion, square roots, halving, sums of several products in the quadratic extension,
reading and writing bytes, the extensions of degree 6 and 12, the curve and its groups, the pairing, SHA-256, hashing to
the curve, and signatures. Nothing connects these to a definition. They rest on [tests](#tests) and on reading.

> [!NOTE]
> "Never panics" isn't "right". Where a sum or an index couldn't be shown to be fine, the code goes on with a limit or a
> zero. That is meant for cases that can't come up, and nothing proves that they can't.

### What the proofs rest on

- **The contracts.** A proof shows that the code does what they say. Read them in
  [`laws.rt`](bls12_381/src/laws.rt), with the definitions in [`specs/Lib.antt`](bls12_381/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable that it has verified, such as
  [`tests/vector_test`](tests/vector_test), and not to a library by itself.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list, with the known weak spots.

## What it took

Lines, without comments and blank ones, for the library and its hash:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 3,762 | 141 | 1,220 |

About a fifth of the code is constants. Most of the proofs are about some 300 lines, which are those of the fields. The
absence of panics needs much less: mostly the invariants of loops, since the code is written so that a bound is easy to
see.

## Design

A check of a signature is an equation between two pairings. Both go into one product, so that they share the squarings
and the final power:

```mermaid
flowchart LR
    msg["message"] -- "SHA-256, two maps,<br/>clear the cofactor" --> h["point H of G2"]
    key["public key K<br/>48 bytes, in G1"] --> loop["<b>one Miller loop</b><br/>e(K, H) · e(−G, S)"]
    h --> loop
    sig["signature S<br/>96 bytes, in G2"] -- "on the curve?<br/>in the subgroup?" --> loop
    loop --> final["<b>final power</b>"]
    final --> one{"is it one?"}
    one -- "yes" --> valid["valid"]
    one -- "no" --> invalid["not valid"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class loop,final step
    class valid good
    class invalid bad
```

- **Fields.** Products use Montgomery's method on limbs of 64 bits. Sums of up to six products share one reduction,
  which saves about half of the reductions in the extensions.
- **Inversion** is a binary gcd that takes 31 steps at a time on approximations. Its result is checked by a product, and
  a slower way takes over if it is wrong.
- **Points.** Multiples in G1 use the curve's endomorphism. Sums of many multiples sort the points into buckets, and add
  them in affine coordinates with shared inversions.
- **Batches** check one random combination of all equations. The multipliers have 128 bits, and come from a hash of the
  whole batch.
- **Reading 512 or more keys at once** checks together that they are in G1, with 128 sums over random halves.

## API

| Part | Available |
|:--|:--|
| Keys and signatures | `PublicKey`, `Signature`, `SecretKey` (for tests), with `from_bytes`, `to_bytes`, `aggregate` and more |
| Checks | `verify`, `verify_decoded`, `aggregate_verify`, `fast_aggregate_verify`, `eth_fast_aggregate_verify` |
| Batches | `SignatureSet`, `verify_batch`, `KeySum`, `key_sums`, `PublicKey::from_bytes_all` |
| On bytes | `aggregate`, `eth_aggregate_pubkeys` |
| Fields | `Fp`, `Fr`, `Fp2`, `Fp12`, the traits `Ring` and `Field`, and `FpLaws`, `FrLaws` and `Fp2Laws` with the contracts |
| Points | `G1Affine`, `G2Affine`, `G1`, `G2`, `msm`, `sum`, `sum_of_multiples`, `to_affine_all` |
| Pairing and hash | `pairing`, `pairing_product`, `pairing_check`, `PreparedG2`, `hash_to_g2`, `hash_to_g2_affine` |

The interface is the library's own. Where a name of the Rust crate
[`bls12_381`](https://github.com/zkcrypto/bls12_381) fits, it is there too: `Scalar`, `G1Affine`, `G2Affine`,
`G1Projective`, `G2Projective`, `G2Prepared`, `Gt`, `pairing`, `to_compressed` and `from_compressed`.

### What is missing

- **Constant time.** Neither signing nor anything else has it.
- Making keys from a seed, proofs of possession as functions of their own, and signatures with public keys in G2.
- Hashing to G1, and points in uncompressed form.
- The operators and traits of the Rust crates: write `a.mul(&b)` and not `a * b`. `Scalar::from_bytes` reads a
  big-endian number here, where the Rust crate's is little-endian.
- A `no_std` build.

`pairing` gives the cube of the pairing in the definition, as `blst` and `bls12_381` do. The tests compare its value
with theirs.

## Use it with an AI model

[`skills/bls12_381-rattle`](skills/bls12_381-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, which checks a caller
has to make, and what the contracts give to a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bls12_381-rattle
/plugin install bls12_381-rattle@bls12_381-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bls12_381-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read public keys and a signature from a file, and say which of these messages it is valid for.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bls12_381/src`](bls12_381/src) | The library in Rust, and `laws.rt` with the contracts of the fields |
| [`bls12_381/specs`](bls12_381/specs) | What the limbs of an element stand for |
| [`bls12_381/proofs`](bls12_381/proofs) | The proofs |
| [`bls12_381/tests`](bls12_381/tests) | Tests for Cargo |
| [`hashes`](hashes) | SHA-256, also eight at a time |
| [`example`](example) | A program that is proved never to panic, and [`shares`](example/shares) with a contract |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/vector_test`](tests/vector_test) | The verified program that reads test vectors, with `json` and `yaml` for the files |
| [`tests/oracle`](tests/oracle) | A Rust program that writes cases with `blst` and `bls12_381` |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

A verified program replays these, and all pass:

| Cases | From |
|--:|:--|
| 98 | [bls12-381-tests](https://github.com/ethereum/bls12-381-tests/tree/v0.1.2) v0.1.2: signing, verifying, aggregates, batches, reading points, hashing to G2 |
| 20 | [cryptography-specs](https://github.com/ethereum/cryptography-specs/tree/v0.1.0) v0.1.0: Ethereum's two extra functions |
| 1,140 | The Rust crates `blst` 0.3.17 and `bls12_381` 0.9.2, which had to agree: scalars, sums of points, multiples in both groups, sums of multiples, the value of the pairing, hashes with tags of 1 to 400 bytes, spoiled points, and all kinds of signatures |

Cargo runs 27 unit tests on the same sources. They compare with slower ways to compute the same, and check laws
such as those of the groups.

<details>
<summary><b>Nineteen planted bugs, and the build refused each of them</b></summary>

Twelve of them would make a function panic or run forever:

- the inversion adds up one limb too many
- the inversion doesn't count its rounds, so it never ends
- a carry between the digits of a scalar goes past the last limb
- a digit is read without a check that there is such a limb
- the digit zero is taken for a positive one, which takes one off too much
- the conversion of many points goes one too far
- the sums over buckets divide by a number of buckets that may be zero
- a sum of multiples doesn't look at how many scalars there are
- a multiple of a point doesn't count the bits that are left
- the sparse digits of a number have no end at the last place
- an aggregate reads the message after the one it needs
- the hash to G2 makes one block too many

Seven would make the arithmetic of the fields wrong, and break its contracts:

- a carry between two limbs gets lost
- the reduction picks the wrong one of two numbers
- the reduction never takes the prime off
- a difference below zero is kept
- the product of scalars has a round too few
- in the quadratic extension, `u * u` is taken for one
- a row of a long product adds the upper half of the wrong limb

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was therefore
read against its contract too, and breaks it. Five more bugs were refused too and aren't counted, because their
proofs failed only over such a name.

</details>

<details>
<summary><b>Fourteen planted bugs that the build accepts, and the vectors catch</b></summary>

These make a result wrong in code that has no contract. The build has nothing to say about them, which shows where the
proofs end. After each, at least one official vector or one case of the two Rust crates failed.

- a factor is left out of the product in the extension of degree 6
- the sum of a point and itself is infinity
- a multiple of a point leaves out the top digit
- signatures aren't checked to be in G2
- the public key at infinity is accepted
- the sign of y is ignored when a point is read
- infinity is accepted with a sign
- x is accepted with the prime added to it
- the hash leaves out the length of the tag
- the hash cuts a long tag short
- the hash picks the wrong one of two roots
- the last power of the pairing leaves out a factor
- all signatures of a batch get the same multiplier
- an aggregate of no keys and no messages is accepted

The official vectors alone don't notice at least three of these: the sum, the prime, and the long tag. The cases of the
two Rust crates were extended for them.

</details>

## Benchmarks

One call on one core, and the lower the better: the shortest of 15 runs.

| | bls12_381-rattle | `blst` 0.3.17 | `bls12_381` 0.9.2 |
|:--|--:|--:|--:|
| Product in the base field | 66 ns | 46 ns | - |
| Product of scalars | 29 ns | 27 ns | 36 ns |
| Scalar times a point of G1 | 123 µs | 115 µs | 276 µs |
| Scalar times a point of G2 | 538 µs | 245 µs | 780 µs |
| Pairing | 1.53 ms | 0.89 ms | 1.81 ms |
| Hash to G2 | 376 µs | 250 µs | 778 µs |
| Read a public key, with its check | 109 µs | 78 µs | 150 µs |
| Read a signature, with its check | 168 µs | 111 µs | 365 µs |
| `sign` | 0.94 ms | 0.51 ms | - |
| `verify` | 2.52 ms | 1.39 ms | - |
| `fast_aggregate_verify`, 512 keys | 2.80 ms | 1.89 ms | - |
| Batch of 64 signatures | 60.1 ms | 54.6 ms | - |
| Sum of 4,096 multiples in G1 | 67.5 ms | 60.6 ms | - |

The machine is a virtual one with 32 threads of an Intel Xeon at 2.20 GHz under Linux. Other work was running on it,
with a load of about 23, so the two sides ran in turn, five times each, and the table has the lowest of all. Single
turns were up to about twice as slow. Compare the columns rather than trust the last digits.

`blst` is written in assembly, with instructions for long carries. This library is plain code for every x86-64 processor
in its fields. A dash means that the crate has no such public function, or that it wasn't measured. To run it yourself:

```sh
bazel run //bench
cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Is this library verified?** It is proved never to panic, always to end and to have no undefined behaviour, and its
field arithmetic is proved to be right. The rest of its results are tested. So don't call the library verified without
saying which of these you mean.

**Why does it matter that it never panics?** A node of a network checks signatures and keys that anyone may send. A bad
index or an endless loop there lets a stranger stop the node.

**Is the version that Cargo builds as good?** It is the same code, but rustc compiles it, and nothing is proved about
that. It also hashes with `hashes/src/lanes.rs`, a plain stand-in for the vectors of Rattle's library.

**May I sign with it?** With toy keys. How long `sign` takes depends on the key, so someone who can measure it may learn
the key.

**A batch isn't valid. Which signature is wrong?** `verify_batch` doesn't say. Check them one by one, or by halves.

## Security

See [SECURITY.md](SECURITY.md). Nothing here is constant-time: the library must not be used with real secret keys.
Nobody has audited it.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License and credits

[GPL-3.0](LICENSE). The code comes from the crates `bls` and `hashes` of
[eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle/tree/662f654fcafd02ec31337723d4696c64a150d649), at commit
`662f654`:

- **Unchanged**: the modules for the higher extensions, points, sums, pairings, batches and signatures, the constants
  and the script that derives them, SHA-256, and most tests.
- **Changed**: `fp.rs`, `fr.rs`, `fp2.rs`, `limbs.rs` and `invert.rs`, whose arithmetic moved into `impl`s of the traits
  with contracts, and `hash_to_g2.rs`, which now hashes tags of more than 255 bytes as the RFC says.
- **New**: the contracts, the specification and the proofs about the fields, `names.rs`, the example, the comparison
  with the Rust crates, and the benchmarks.

The map to G2 and its isogeny follow [RFC 9380](https://www.rfc-editor.org/rfc/rfc9380).
[THIRD_PARTY.md](THIRD_PARTY.md) says more about the sources.
