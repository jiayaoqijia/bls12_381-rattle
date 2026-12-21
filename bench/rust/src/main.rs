// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark of `bench/src/main.rs`, by `blst` and by `bls12_381`. All on one core: the
// functions of `blst` that would start threads are left out, or called for what one thread does.

use blst::min_pk::*;
use blst::*;
use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{pairing, G1Affine, G1Projective, G2Affine, G2Projective, Scalar};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;
const SUITE: &[u8] = b"BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_POP_";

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

fn bytes(i: u64) -> [u8; 32] {
    let mut bytes = [1; 32];
    bytes[24..].copy_from_slice(&i.wrapping_mul(0x9e37_79b9_7f4a_7c15).to_be_bytes());
    bytes[16..24].copy_from_slice(&i.wrapping_mul(0xbf58_476d_1ce4_e5b9).to_be_bytes());
    bytes
}

fn secret(i: u64) -> SecretKey {
    SecretKey::from_bytes(&bytes(i)).unwrap()
}

fn scalar(i: u64) -> Scalar {
    let mut bytes = bytes(i);
    bytes.reverse();
    Scalar::from_bytes(&bytes).unwrap()
}

fn with_blst() {
    println!("blst 0.3.17");
    let message = [7u8; 32];
    let keys: Vec<PublicKey> = (1..513).map(|i| secret(i).sk_to_pk()).collect();
    let signatures: Vec<Signature> = (1..513).map(|i| secret(i).sign(&message, SUITE, &[])).collect();
    let one = signatures[0].to_bytes();
    let refs: Vec<&Signature> = signatures.iter().collect();
    let all = AggregateSignature::aggregate(&refs, false).unwrap().to_signature().to_bytes();
    let key = keys[0].to_bytes();
    let little = scalar(1).to_bytes();
    unsafe {
        let (mut a1, mut a2) = (blst_p1_affine::default(), blst_p2_affine::default());
        blst_p1_uncompress(&mut a1, key.as_ptr());
        blst_p2_uncompress(&mut a2, one.as_ptr());
        let (mut p1, mut p2) = (blst_p1::default(), blst_p2::default());
        blst_p1_from_affine(&mut p1, &a1);
        blst_p2_from_affine(&mut p2, &a2);
        let x = a1.x;
        let mut k = blst_fr::default();
        let mut number = blst_scalar::default();
        blst_scalar_from_lendian(&mut number, little.as_ptr());
        blst_fr_from_scalar(&mut k, &number);
        time("product in the base field", 100_000, || {
            let mut out = blst_fp::default();
            blst_fp_mul(&mut out, black_box(&x), black_box(&x));
            out
        });
        time("product of scalars", 100_000, || {
            let mut out = blst_fr::default();
            blst_fr_mul(&mut out, black_box(&k), black_box(&k));
            out
        });
        time("scalar times a point of G1", 100, || {
            let mut out = blst_p1::default();
            blst_p1_mult(&mut out, &p1, black_box(&little).as_ptr(), 255);
            out
        });
        time("scalar times a point of G2", 50, || {
            let mut out = blst_p2::default();
            blst_p2_mult(&mut out, &p2, black_box(&little).as_ptr(), 255);
            out
        });
        time("pairing", 10, || {
            let (mut looped, mut out) = (blst_fp12::default(), blst_fp12::default());
            blst_miller_loop(&mut looped, black_box(&a2), black_box(&a1));
            blst_final_exp(&mut out, &looped);
            out
        });
        time("hash to G2", 50, || {
            let mut out = blst_p2::default();
            blst_hash_to_g2(&mut out, black_box(&message).as_ptr(), 32, b"tag".as_ptr(), 3, std::ptr::null(), 0);
            out
        });
        time("read a public key", 100, || PublicKey::key_validate(black_box(&key)));
        time("read a signature", 100, || Signature::sig_validate(black_box(&one), false));
        time("sign", 20, || secret(1).sign(black_box(&message), SUITE, &[]));
        time("verify", 10, || {
            let signature = Signature::sig_validate(&one, false).unwrap();
            signature.verify(false, black_box(&message), SUITE, &[], &keys[0], false)
        });
        time("fast_aggregate_verify, 512 keys", 5, || {
            let refs: Vec<&PublicKey> = keys.iter().collect();
            let signature = Signature::sig_validate(&all, false).unwrap();
            signature.fast_aggregate_verify(false, black_box(&message), SUITE, &refs)
        });

        // Its function for many signatures starts threads, so this is what one of them does.
        let messages: Vec<[u8; 32]> = (0..64).map(|i| [i as u8; 32]).collect();
        let each: Vec<Signature> =
            (0..64).map(|i| secret(i as u64 + 1).sign(&messages[i], SUITE, &[])).collect();
        time("batch of 64 signatures", 1, || {
            let mut pairs = Pairing::new(true, SUITE);
            for i in 0..64 {
                let random = bytes(i as u64 + 99);
                let (key, signature): (&blst_p1_affine, &blst_p2_affine) = ((&keys[i]).into(), (&each[i]).into());
                let error = pairs.mul_n_aggregate(key, false, signature, false, &random[16..], 128, &messages[i], &[]);
                assert!(error == BLST_ERROR::BLST_SUCCESS);
            }
            pairs.commit();
            assert!(pairs.finalverify(None));
        });

        let points: Vec<blst_p1_affine> = (0..4096)
            .map(|i| {
                let point: &blst_p1_affine = (&keys[i % 512]).into();
                *point
            })
            .collect();
        let mut scalars: Vec<u8> = Vec::new();
        for i in 0..4096 {
            scalars.extend(scalar(i + 1).to_bytes());
        }
        let size = blst_p1s_mult_pippenger_scratch_sizeof(4096) / 8;
        time("sum of 4096 multiples in G1", 1, || {
            let mut scratch: Vec<limb_t> = vec![0; size];
            let mut out = blst_p1::default();
            let lists = [points.as_ptr(), std::ptr::null()];
            let numbers = [scalars.as_ptr(), std::ptr::null()];
            blst_p1s_mult_pippenger(&mut out, lists.as_ptr(), 4096, numbers.as_ptr(), 255, scratch.as_mut_ptr());
            out
        });
    }
}

fn with_bls12_381() {
    println!("bls12_381 0.9.2");
    let message = [7u8; 32];
    let k = scalar(1);
    let g1 = G1Affine::from(G1Projective::generator() * k);
    let hashed = <G2Projective as HashToCurve<ExpandMsgXmd<sha2::Sha256>>>::hash_to_curve([&message[..]], SUITE);
    let g2 = G2Affine::from(hashed * k);
    let (key, signature) = (g1.to_compressed(), g2.to_compressed());
    let (p1, p2) = (G1Projective::from(g1), G2Projective::from(g2));
    time("product of scalars", 100_000, || black_box(&k) * black_box(&k));
    time("scalar times a point of G1", 100, || p1 * black_box(&k));
    time("scalar times a point of G2", 50, || p2 * black_box(&k));
    time("pairing", 10, || pairing(black_box(&g1), black_box(&g2)));
    time("hash to G2", 50, || {
        <G2Projective as HashToCurve<ExpandMsgXmd<sha2::Sha256>>>::hash_to_curve(black_box([&message[..]]), b"tag")
    });
    time("read a public key", 100, || G1Affine::from_compressed(black_box(&key)));
    time("read a signature", 100, || G2Affine::from_compressed(black_box(&signature)));
}

fn main() {
    with_blst();
    with_bls12_381();
}
