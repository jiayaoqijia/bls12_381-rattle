// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the library, on one core. `bench/rust` times two Rust crates with the same inputs.

use bls12_381::{
    Fp, Fr, G1Affine, PublicKey, Ring, SecretKey, Signature, SignatureSet,
    fast_aggregate_verify, hash_to_g2, msm, pairing, verify, verify_batch,
};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;

/// Prints the shortest time of some runs, in nanoseconds for one call.
fn time<T>(name: &str, calls: usize, f: impl Fn() -> T) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..calls {
            black_box(f());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<32} {:>12} ns", name, best / calls as u64);
}

fn secret(i: u64) -> SecretKey {
    let mut bytes = [1; 32];
    bytes[24..].copy_from_slice(&i.wrapping_mul(0x9e37_79b9_7f4a_7c15).to_be_bytes());
    bytes[16..24].copy_from_slice(&i.wrapping_mul(0xbf58_476d_1ce4_e5b9).to_be_bytes());
    SecretKey::from_bytes(&bytes).unwrap()
}

/// The scalar of a secret key above.
fn scalar(i: u64) -> Fr {
    let mut bytes = [1; 32];
    bytes[24..].copy_from_slice(&i.wrapping_mul(0x9e37_79b9_7f4a_7c15).to_be_bytes());
    bytes[16..24].copy_from_slice(&i.wrapping_mul(0xbf58_476d_1ce4_e5b9).to_be_bytes());
    Fr::from_bytes(&bytes).unwrap()
}

fn main() {
    let message = [7u8; 32];
    let mut keys: Vec<PublicKey> = Vec::new();
    let mut signatures: Vec<Signature> = Vec::new();
    for i in 1..513 {
        keys.push(secret(i).public_key());
        signatures.push(secret(i).sign(&message));
    }
    let one = signatures[0].to_bytes();
    let all = Signature::aggregate(&signatures).to_bytes();
    let key = keys[0].to_bytes();
    assert!(verify(&keys[0], &message, &one));
    assert!(fast_aggregate_verify(&keys, &message, &all));

    let x: Fp = keys[0].point().x;
    let k = scalar(1);
    let g1 = *keys[0].point();
    let g2 = *signatures[0].point();
    time("product in the base field", 100_000, || black_box(&x).mul(black_box(&x)));
    time("product of scalars", 100_000, || black_box(&k).mul(black_box(&k)));
    time("scalar times a point of G1", 100, || g1.to_jacobian().mul_fr(black_box(&k)));
    time("scalar times a point of G2", 50, || {
        g2.to_jacobian().mul(&black_box(&k).number())
    });
    time("pairing", 10, || pairing(black_box(&g1), black_box(&g2)));
    time("hash to G2", 50, || hash_to_g2(black_box(&message), b"tag"));
    time("read a public key", 100, || PublicKey::from_bytes(black_box(&key)));
    time("read a signature", 100, || Signature::from_bytes(black_box(&one)));
    time("sign", 20, || secret(1).sign(black_box(&message)));
    time("verify", 10, || verify(&keys[0], black_box(&message), &one));
    time("fast_aggregate_verify, 512 keys", 5, || {
        fast_aggregate_verify(&keys, black_box(&message), &all)
    });

    let mut sets: Vec<SignatureSet> = Vec::new();
    for i in 0..64 {
        let message = [i as u8; 32];
        let signature = secret(i as u64 + 1).sign(&message).to_bytes();
        sets.push(SignatureSet::new(&keys[i..i + 1], &message, &signature).unwrap());
    }
    assert!(verify_batch(&sets));
    time("batch of 64 signatures", 1, || verify_batch(black_box(&sets)));

    let mut points: Vec<G1Affine> = Vec::new();
    let mut scalars: Vec<Fr> = Vec::new();
    for i in 0..4096u64 {
        points.push(*keys[i as usize % 512].point());
        scalars.push(scalar(i + 1));
    }
    time("sum of 4096 multiples in G1", 1, || msm(black_box(&points), &scalars));
}
