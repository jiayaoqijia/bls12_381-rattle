---
name: bls12_381-rattle
description: "Use bls12_381-rattle, the curve BLS12-381 with pairings, hashing to G2 and BLS signatures for Rattle. Use when Rattle or Rust code verifies or aggregates BLS signatures, checks Ethereum validators' keys, or needs pairings, multiples of points or arithmetic in the curve's fields. Proved never to panic; only its field arithmetic is proved to give right results."
license: GPL-3.0-only
---

# bls12_381-rattle

BLS signatures with public keys in G1 (48 bytes) and signatures in G2 (96 bytes), and the curve under them.

**What you may claim.** Every function is proved to have no undefined behaviour, never to panic and always to end. The
arithmetic of `Fp`, `Fr` and `Fp2` is proved to give the right numbers. That points, pairings, hashes and signatures are
right is tested, and not proved. So never write that the signatures or a program's checks are "verified" or "proved
correct".

**Never use it with real secret keys.** `SecretKey` signs in variable time. It is for tests and tools.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bls12_381-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/bls12_381-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bls12_381_rattle")
   local_path_override(module_name = "bls12_381_rattle", path = "../bls12_381-rattle")
   ```

3. Add `"@bls12_381_rattle//bls12_381"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

A plain Rust project can depend on the folder `bls12_381` with `path = ".."` and stable Rust. Then nothing is proved.

[`example`](../../example) is a whole program that is proved never to panic. Copy from it, since every build of the
library checks it.

## Call it

```rust
use bls12_381::{PublicKey, SignatureSet, fast_aggregate_verify, verify, verify_batch};

let key = PublicKey::from_bytes(&key_bytes)?;               // None unless in G1 and not infinity
let one = verify(&key, message, &signature_bytes);          // false also for bytes that aren't a signature
let many = fast_aggregate_verify(&keys, message, &signature_bytes);      // one message, false without keys

let set = SignatureSet::new(&keys, &message_32, &signature_bytes)?;      // a message of 32 bytes
let all = verify_batch(&sets);                              // true for no sets
```

- **Bytes** are the compressed form of Zcash that Ethereum uses. Reading a key or a signature checks its subgroup.
- **Many keys**: `PublicKey::from_bytes_all` reads them for less than half the price of one at a time, from 512 on.
- **Different messages**: `aggregate_verify(&keys, &messages, &signature_bytes)`.
- **A batch that fails doesn't say which signature is wrong.** Check them one by one, or by halves.
- **Same message**: `fast_aggregate_verify` is only safe if each key's owner has proved to know its secret key.
- **Ethereum**: `eth_fast_aggregate_verify` accepts the signature at infinity for no keys, and `eth_aggregate_pubkeys`
  adds keys up.
- **Points and scalars**: `G1Affine`, `G2Affine`, `msm(&points, &scalars)`, `pairing(&p, &q)`, `Fr::from_bytes` (big
  endian, below the order). There are no operators, so write `a.mul(&b)` with `use bls12_381::Ring`.
- **An `Affine` made from its fields isn't checked.** Use `from_bytes` for what comes from outside.

## Prove with it

That your own program doesn't panic: calls to the library add no goals, since it is `#![total]`. Put `#![never_panics]`
in the root, as [`example/src/never_panics.rt`](../../example/src/never_panics.rt) does, and note that `println!` may
panic, where `write_all` doesn't.

About numbers: call the functions with contracts, which are those of `FpLaws`, `FrLaws` and `Fp2Laws`.
[`src/laws.rt`](../../bls12_381/src/laws.rt) has all of them. The methods of `Ring` have no contract.

```rattle
let step = <Fr as FrLaws>::mul(slope, x);
let share = <Fr as FrLaws>::add(secret, &step);
```

`Rattle.bls12_381.specs` has the words:

| Word | Meaning |
|:--|:--|
| `number a`, `scalar a` | The number that an `Fp` or an `Fr` stands for |
| `Reduced a`, `ReducedScalar a`, `ReducedPair a` | The limbs are below the prime. The contracts ask it of inputs, and promise it for results |
| `Same m n`, `SameScalar m n` | Two numbers are equal modulo the prime |

[`example/shares`](../../example/shares) is a function with such a contract. The default tactic proves it.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- Don't weaken a contract, and don't use `unproved`, `proved = False` or an axiom, because then the proof says nothing.
- Test against known signatures too, since the proofs don't cover the results.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
