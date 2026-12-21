# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

What you would like to know is: *this library checks signatures rightly.* What is proved is less: *no call has undefined
behaviour or panics, each one ends, and the arithmetic of the fields below it is right.*

## What is proved

**No function in `bls12_381` and `hashes` panics, and each one ends, whatever its input.** That is `#![total]` in
[`bls12_381/src/total.rt`](bls12_381/src/total.rt) and [`hashes/src/total.rt`](hashes/src/total.rt), the roots that
Bazel builds from. They only list the modules, which are the same ones that Cargo builds. The two crates that read the
test files, `tests/json` and `tests/yaml`, have it too.

**The base field, the scalar field and the quadratic extension compute the right numbers**, as far as
[`bls12_381/src/laws.rt`](bls12_381/src/laws.rt) says: addition, subtraction, multiplication, squaring in the extension,
and the conversions between numbers and limbs. [`bls12_381/specs/Lib.antt`](bls12_381/specs/Lib.antt) defines which
number the limbs stand for. The contracts ask that the limbs of the inputs are below the prime, and promise the same for
the result.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. The example is also proved never to panic, by
[`#![never_panics]`](example/src/never_panics.rt). The other two may panic.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` block here, no foreign code, no `proved = False`, no `unproved` module and no axiom. This prints
  nothing:

  ```bash
  grep -rnE "proved|axioms|cc_deps" --include=BUILD.bazel bls12_381 hashes example tests bench
  grep -rnE "unsafe|extern" --include='*.r[st]' --exclude-dir=oracle --exclude-dir=rust bls12_381 hashes example tests bench
  ```

  The programs that call `blst`, in `tests/oracle` and `bench/rust`, do have `unsafe` blocks. Cargo builds those, and no
  proof is about them.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the results right: points, pairings, hashes, signatures? | [Tests](README.md#tests): 118 official vectors, and 1,140 cases with the answers of `blst` and `bls12_381` |
| Are inversion, square roots, halving, the sums of several products in the extension, and reading and writing bytes right? | The same tests. They have no contract |
| Do the methods of `Ring`, such as `a.mul(&b)`, do what the contracts say? | They call the functions with contracts, in one line each. That is by reading |
| Are the limbs always below the prime, as the contracts ask? | By reading. A type doesn't hold it as an invariant, and `Fp(limbs)` can be made from any limbs |
| Does the time depend on the data? | Yes, also on secret keys. **Don't use this library with real secret keys** |
| Does it end in good time? | It is proved to end, but not how soon |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |
| What does Cargo build? | Nothing is proved about that. Those programs rely on `rustc`. They also hash with `hashes/src/lanes.rs` in place of the vectors of Rattle's library, so Cargo's tests say nothing about those |

**"Never panics" isn't "right".** Where a sum, an index or a division couldn't be shown to be fine, the code goes on
with a limit or a zero, or says no. That is meant for cases that can't come up, but nothing proves that they can't.

## Known weak spots

- `verify_batch` checks one combination of all equations, with multipliers of 128 bits from a hash of the whole batch.
  Someone who can find a batch that cancels out, which takes about 2^128 tries, gets a wrong signature through.
- If a batch is wrong, nothing says which signature it was.
- When `PublicKey::from_bytes_all` gets 512 or more keys, it checks together that they are in G1: 128 sums, each over a
  half of the keys that a hash of all of them picks. Someone who can find keys that fit, which takes about 2^128 tries,
  gets a key from outside the group through. `PublicKey::from_bytes` checks a key by itself.
- `SecretKey` signs in variable time, and its memory isn't wiped. It is there for tests and tools.
- `fast_aggregate_verify` is only safe if each key came with a proof that its owner knows the secret key. Nothing here
  asks for one: `eth_fast_aggregate_verify` relies on Ethereum's deposits.
- `pairing`, `msm` and `sums_of_multiples` take points as they are. Whoever makes an `Affine` from its two public fields
  has to know that it is on the curve and in the subgroup. `from_bytes` checks both, and `from_bytes_unchecked` only the
  first.

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new, and nobody has read all of it.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was verified, so they would show a wrong result.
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
