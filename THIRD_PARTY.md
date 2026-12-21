# Third-party sources

Everything here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere.

## eth-cl-rattle

The code comes from
[eth-cl-rattle](https://github.com/jiayaoqijia/eth-cl-rattle/tree/662f654fcafd02ec31337723d4696c64a150d649) at commit
`662f654`, by the same author and under the same license.

| Here | There | |
|:--|:--|:--|
| `bls12_381/src/`: `batch.rs`, `constants.rs`, `curve.rs`, `field.rs`, `fp6.rs`, `fp12.rs`, `g1.rs`, `g2.rs`, `msm.rs`, `pairing.rs`, `signatures.rs`, and `tests/` except `fp.rs` | `crates/bls/src` | Unchanged |
| `bls12_381/tools/constants.py`, `bls12_381/tests/vectors_common` | `crates/bls` | Unchanged |
| `bls12_381/src/`: `fp.rs`, `fr.rs`, `fp2.rs`, `limbs.rs`, `invert.rs` | `crates/bls/src` | The arithmetic moved into `impl`s of traits with contracts. The steps are the same |
| `bls12_381/src/hash_to_g2.rs` | `crates/bls/src` | Tags of more than 255 bytes are hashed, as RFC 9380 says, and no longer cut short |
| `bls12_381/src/lib.rs`, `total.rt`, `tests/fp.rs`, `bls12_381/proofs/Lib.antt` and `Invariants.antt`, `bls12_381/tests/vectors.rs` and `speed.rs` | `crates/bls` | Changed for the new modules and names |
| `hashes/` | `crates/hashes` | SHA-256 only, whose code is unchanged. Keccak was left out |
| `tests/json`, `tests/yaml`, `tests/vector_test` | `crates/json`, `crates/yaml`, `tests/conformance` | The readers are unchanged. The program has the handlers for signatures, and new ones |

New are `bls12_381/src/laws.rt`, `src/cargo/laws.rs` and `src/names.rs`, `bls12_381/specs`, the other files of
`bls12_381/proofs`, `example`, `bench`, `tests/oracle`, `tests/get_vectors.sh`, the skill and the documents.

## Specifications

| What | From | License |
|:--|:--|:--|
| The map to the curve's second group and its isogeny | [RFC 9380](https://www.rfc-editor.org/rfc/rfc9380), sections 8.8 and E.3 | The [IETF Trust's terms](https://trustee.ietf.org/license-info/) |
| What Ethereum adds to the signatures | The [consensus specs](https://github.com/ethereum/consensus-specs/tree/v1.7.0) v1.7.0 | CC0 |

`bls12_381/tools/constants.py` derives the other constants of the curve from its parameter, and checks them. The papers
that the code follows are named where it does.

## Not in this repository

- **Test vectors.** `tests/get_vectors.sh` downloads those of
  [bls12-381-tests](https://github.com/ethereum/bls12-381-tests) and of the [cryptography
  specs](https://github.com/ethereum/cryptography-specs), which are CC0. They keep their own licenses.
- **The Rust crates** [`blst`](https://github.com/supranational/blst) (Apache-2.0) and
  [`bls12_381`](https://github.com/zkcrypto/bls12_381) (MIT or Apache-2.0). `tests/oracle` and `bench/rust` depend on
  them, and `cargo` downloads them. Some names in `src/names.rs` are those of the second one. No code comes from either.
- **[Rattle](https://github.com/anthropics/rattle)** and its standard library, under the Apache License 2.0. A program
  that you build contains parts of them.

The random numbers in `tests/oracle/src/main.rs` come from SplitMix64, by Sebastiano Vigna, which is in the public
domain.
