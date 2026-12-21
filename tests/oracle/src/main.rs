// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases in the layout of ethereum/bls12-381-tests, with the answers of `blst`.
// Wherever `bls12_381` has the same function, the two have to agree.

use blst::min_pk::{AggregateSignature, PublicKey, SecretKey, Signature};
use blst::*;
use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{G1Affine, G1Projective, G2Affine, G2Projective, Scalar};
use group::Curve;
use std::fmt::Write;
use std::fs;

const SUITE: &[u8] = b"BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_POP_";

/// SplitMix64, by Sebastiano Vigna, in the public domain.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    fn array<const N: usize>(&mut self) -> [u8; N] {
        self.bytes(N).try_into().unwrap()
    }

    fn scalar(&mut self) -> Scalar {
        Scalar::from_bytes_wide(&self.array())
    }

    fn key(&mut self) -> SecretKey {
        SecretKey::from_bytes(&big_endian(&self.scalar())).unwrap()
    }

    fn message(&mut self) -> Vec<u8> {
        let len = [0, 1, 31, 32, 33, 55, 56, 64, 100, 200][self.below(10)];
        self.bytes(len)
    }
}

fn big_endian(scalar: &Scalar) -> [u8; 32] {
    let mut bytes = scalar.to_bytes();
    bytes.reverse();
    bytes
}

fn hex(bytes: &[u8]) -> String {
    let mut text = "0x".to_string();
    for byte in bytes {
        write!(text, "{byte:02x}").unwrap();
    }
    text
}

fn quoted(bytes: &[u8]) -> String {
    format!("'{}'", hex(bytes))
}

fn list(items: &[Vec<u8>]) -> String {
    let items: Vec<String> = items.iter().map(|item| quoted(item)).collect();
    format!("[{}]", items.join(", "))
}

struct Writer {
    folder: String,
    count: usize,
}

impl Writer {
    fn case(&mut self, handler: &str, fields: &[(&str, String)], output: String) {
        let folder = format!("{}/{handler}", self.folder);
        fs::create_dir_all(&folder).unwrap();
        let fields: Vec<String> = fields.iter().map(|(k, v)| format!("{k}: {v}")).collect();
        let text = format!("{{input: {{{}}}, output: {output}}}\n", fields.join(", "));
        self.text(&folder, text);
    }

    fn list_case(&mut self, handler: &str, items: &[Vec<u8>], output: String) {
        let folder = format!("{}/{handler}", self.folder);
        fs::create_dir_all(&folder).unwrap();
        self.text(&folder, format!("{{input: {}, output: {output}}}\n", list(items)));
    }

    fn text(&mut self, folder: &str, text: String) {
        fs::write(format!("{folder}/{:05}.yaml", self.count), text).unwrap();
        self.count += 1;
    }
}

fn is_ok(error: BLST_ERROR) -> bool {
    error == BLST_ERROR::BLST_SUCCESS
}

fn verifies(key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    match (PublicKey::from_bytes(key), Signature::from_bytes(signature)) {
        (Ok(key), Ok(signature)) => {
            is_ok(signature.verify(true, message, SUITE, &[], &key, true))
        }
        _ => false,
    }
}

fn verify(random: &mut Random, out: &mut Writer) {
    for i in 0..60 {
        let secret = random.key();
        let mut message = random.message();
        let mut key = secret.sk_to_pk().to_bytes().to_vec();
        let mut signature = secret.sign(&message, SUITE, &[]).to_bytes().to_vec();
        out.case(
            "sign",
            &[("privkey", quoted(&secret.to_bytes())), ("message", quoted(&message))],
            quoted(&signature),
        );
        match i % 6 {
            0 | 1 => {}
            2 => message.push(0),
            3 => key = random.key().sk_to_pk().to_bytes().to_vec(),
            4 => signature = random.key().sign(&message, SUITE, &[]).to_bytes().to_vec(),
            _ => {
                let at = random.below(96);
                signature[at] ^= 1 << random.below(8);
            }
        }
        let answer = verifies(&key, &message, &signature);
        assert_eq!(answer, i % 6 < 2);
        out.case(
            "verify",
            &[("pubkey", quoted(&key)), ("message", quoted(&message)), ("signature", quoted(&signature))],
            answer.to_string(),
        );
    }
}

fn aggregates(random: &mut Random, out: &mut Writer) {
    for i in 0..30 {
        let count = [1, 2, 3, 8, 33, 130][i % 6];
        let secrets: Vec<SecretKey> = (0..count).map(|_| random.key()).collect();
        let mut keys: Vec<PublicKey> = secrets.iter().map(|s| s.sk_to_pk()).collect();
        let message = random.message();
        let same: Vec<Signature> = secrets.iter().map(|s| s.sign(&message, SUITE, &[])).collect();
        let bytes: Vec<Vec<u8>> = same.iter().map(|s| s.to_bytes().to_vec()).collect();
        let sum = AggregateSignature::aggregate(&same.iter().collect::<Vec<_>>(), true).unwrap();
        let sum = sum.to_signature();
        out.list_case("aggregate", &bytes, quoted(&sum.to_bytes()));
        if i % 3 == 2 {
            keys[0] = random.key().sk_to_pk();
        }
        let refs: Vec<&PublicKey> = keys.iter().collect();
        let answer = is_ok(sum.fast_aggregate_verify(true, &message, SUITE, &refs));
        assert_eq!(answer, i % 3 != 2);
        let key_bytes: Vec<Vec<u8>> = keys.iter().map(|k| k.to_bytes().to_vec()).collect();
        out.case(
            "fast_aggregate_verify",
            &[("pubkeys", list(&key_bytes)), ("message", quoted(&message)), ("signature", quoted(&sum.to_bytes()))],
            answer.to_string(),
        );

        // Each its own message.
        let mut messages: Vec<Vec<u8>> = (0..count).map(|_| random.array::<32>().to_vec()).collect();
        let keys: Vec<PublicKey> = secrets.iter().map(|s| s.sk_to_pk()).collect();
        let each: Vec<Signature> =
            secrets.iter().zip(&messages).map(|(s, m)| s.sign(m, SUITE, &[])).collect();
        if i % 3 == 1 {
            let at = random.below(count);
            messages[at][random.below(32)] ^= 1;
        }
        let sum = AggregateSignature::aggregate(&each.iter().collect::<Vec<_>>(), true).unwrap();
        let sum = sum.to_signature();
        let refs: Vec<&PublicKey> = keys.iter().collect();
        let texts: Vec<&[u8]> = messages.iter().map(|m| &m[..]).collect();
        let answer = is_ok(sum.aggregate_verify(true, &texts, SUITE, &refs, true));
        assert_eq!(answer, i % 3 != 1);
        let key_bytes: Vec<Vec<u8>> = keys.iter().map(|k| k.to_bytes().to_vec()).collect();
        out.case(
            "aggregate_verify",
            &[("pubkeys", list(&key_bytes)), ("messages", list(&messages)), ("signature", quoted(&sum.to_bytes()))],
            answer.to_string(),
        );
        let each: Vec<Vec<u8>> = each.iter().map(|s| s.to_bytes().to_vec()).collect();
        out.case(
            "batch_verify",
            &[("pubkeys", list(&key_bytes)), ("messages", list(&messages)), ("signatures", list(&each))],
            answer.to_string(),
        );
    }
}

fn reading(random: &mut Random, out: &mut Writer) {
    for i in 0..120 {
        // Points of the groups, some with a bit flipped, and otherwise any bytes, about half of
        // which are points of the curve, though not of the group.
        let mut g1 = if i % 3 == 0 {
            G1Affine::from(G1Projective::generator() * random.scalar()).to_compressed()
        } else {
            let mut bytes: [u8; 48] = random.array();
            bytes[0] = bytes[0] % 0x1a | 0x80 | (bytes[0] & 0x20);
            bytes
        };
        let mut g2 = if i % 3 == 0 {
            G2Affine::from(G2Projective::generator() * random.scalar()).to_compressed()
        } else {
            let mut bytes: [u8; 96] = random.array();
            bytes[0] = bytes[0] % 0x1a | 0x80 | (bytes[0] & 0x20);
            bytes[48] %= 0x1a;
            bytes
        };
        if i % 6 == 3 {
            g1[random.below(48)] ^= 1 << random.below(8);
            g2[random.below(96)] ^= 1 << random.below(8);
        }
        read_both(&g1, &g2, out);
    }
    // Points of the groups again, but with the prime added to x where that fits.
    for _ in 0..12 {
        let (mut g1, mut g2) = ([0xff; 48], [0; 96]);
        while g1[0] & 0x1f > 4 {
            g1 = G1Affine::from(G1Projective::generator() * random.scalar()).to_compressed();
            g2 = G2Affine::from(G2Projective::generator() * random.scalar()).to_compressed();
        }
        read_both(&g1, &g2, out);
        add_prime(&mut g1);
        add_prime(&mut g2[48..]);
        read_both(&g1, &g2, out);
    }
}

/// Adds the prime of the base field to a big-endian number.
fn add_prime(bytes: &mut [u8]) {
    let below = (-G1Affine::generator()).to_uncompressed();
    let above = G1Affine::generator().to_uncompressed();
    // The two y add up to the prime.
    let mut carry = 0;
    for i in (0..48).rev() {
        carry += bytes[i] as u32 + below[48 + i] as u32 + above[48 + i] as u32;
        bytes[i] = carry as u8;
        carry >>= 8;
    }
}

/// Writes whether two points can be read, which both crates have to agree on.
fn read_both(g1: &[u8; 48], g2: &[u8; 96], out: &mut Writer) {
    let first = unsafe {
        let mut point = blst_p1_affine::default();
        is_ok(blst_p1_uncompress(&mut point, g1.as_ptr())) && blst_p1_affine_in_g1(&point)
    };
    let second = unsafe {
        let mut point = blst_p2_affine::default();
        is_ok(blst_p2_uncompress(&mut point, g2.as_ptr())) && blst_p2_affine_in_g2(&point)
    };
    assert_eq!(first, bool::from(G1Affine::from_compressed(g1).is_some()));
    assert_eq!(second, bool::from(G2Affine::from_compressed(g2).is_some()));
    out.case("deserialization_G1", &[("pubkey", quoted(g1))], first.to_string());
    out.case("deserialization_G2", &[("signature", quoted(g2))], second.to_string());
}

fn hashing(random: &mut Random, out: &mut Writer) {
    for i in 0..60 {
        let message = random.message();
        let tag = random.bytes([1, 16, 43, 255, 256, 400][i % 6]);
        let bytes = unsafe {
            let (mut point, mut bytes) = (blst_p2::default(), [0; 96]);
            blst_hash_to_g2(
                &mut point, message.as_ptr(), message.len(), tag.as_ptr(), tag.len(), std::ptr::null(), 0,
            );
            blst_p2_compress(bytes.as_mut_ptr(), &point);
            bytes
        };
        if tag.len() <= 255 {
            let other = <G2Projective as HashToCurve<ExpandMsgXmd<sha2::Sha256>>>::hash_to_curve([&message[..]], &tag);
            assert_eq!(G2Affine::from(other).to_compressed(), bytes);
        }
        out.case("hash", &[("message", quoted(&message)), ("tag", quoted(&tag))], quoted(&bytes));
    }
}

/// The product by `blst`.
fn times(point: &G1Affine, scalar: &Scalar) -> [u8; 48] {
    unsafe {
        let (mut affine, mut p, mut bytes) = (blst_p1_affine::default(), blst_p1::default(), [0; 48]);
        assert!(is_ok(blst_p1_uncompress(&mut affine, point.to_compressed().as_ptr())));
        blst_p1_from_affine(&mut p, &affine);
        let mut out = blst_p1::default();
        blst_p1_mult(&mut out, &p, scalar.to_bytes().as_ptr(), 256);
        blst_p1_compress(bytes.as_mut_ptr(), &out);
        bytes
    }
}

fn arithmetic(random: &mut Random, out: &mut Writer) {
    let zero = Scalar::zero();
    let edge = [zero, Scalar::one(), -Scalar::one(), Scalar::from(2).invert().unwrap()];
    for i in 0..100 {
        let a = if i < 16 { edge[i % 4] } else { random.scalar() };
        let b = if i < 16 { edge[i / 4] } else { random.scalar() };
        let fields = [("a", quoted(&big_endian(&a))), ("b", quoted(&big_endian(&b)))];
        out.case("scalar_add", &fields, quoted(&big_endian(&(a + b))));
        out.case("scalar_sub", &fields, quoted(&big_endian(&(a - b))));
        out.case("scalar_mul", &fields, quoted(&big_endian(&(a * b))));
        let inverse = a.invert().unwrap_or(zero);
        out.case("scalar_invert", &fields[..1], quoted(&big_endian(&inverse)));
    }
    for i in 0..40 {
        let k = if i < 4 { edge[i] } else { random.scalar() };
        let g1 = G1Affine::from(G1Projective::generator() * random.scalar());
        let g2 = G2Affine::from(G2Projective::generator() * random.scalar());
        let first = G1Affine::from(g1 * k).to_compressed();
        assert_eq!(first, times(&g1, &k));
        let fields = [("point", quoted(&g1.to_compressed())), ("scalar", quoted(&big_endian(&k)))];
        out.case("multiply_G1", &fields, quoted(&first));
        let fields = [("point", quoted(&g2.to_compressed())), ("scalar", quoted(&big_endian(&k)))];
        out.case("multiply_G2", &fields, quoted(&G2Affine::from(g2 * k).to_compressed()));
    }
    // Also a point and itself, its opposite, and infinity on either side.
    for i in 0..20 {
        let a = G1Affine::from(G1Projective::generator() * random.scalar());
        let c = G2Affine::from(G2Projective::generator() * random.scalar());
        let (none, other) = (G1Affine::identity(), G1Affine::from(a * random.scalar()));
        let (nothing, another) = (G2Affine::identity(), G2Affine::from(c * random.scalar()));
        let (a, b) = [(a, other), (a, a), (a, -a), (none, a), (a, none)][i % 5];
        let (c, d) = [(c, another), (c, c), (c, -c), (nothing, c), (c, nothing)][i % 5];
        let fields = [("a", quoted(&a.to_compressed())), ("b", quoted(&b.to_compressed()))];
        let sum = G1Affine::from(G1Projective::from(a) + b).to_compressed();
        out.case("add_G1", &fields, quoted(&sum));
        let fields = [("a", quoted(&c.to_compressed())), ("b", quoted(&d.to_compressed()))];
        let sum = G2Affine::from(G2Projective::from(c) + d).to_compressed();
        out.case("add_G2", &fields, quoted(&sum));
    }
    for count in [0, 1, 2, 3, 7, 31, 32, 33, 64, 65, 200, 700] {
        let scalars: Vec<Scalar> =
            (0..count).map(|i| if i % 9 == 8 { edge[i % 4] } else { random.scalar() }).collect();
        let mut points: Vec<G1Affine> =
            (0..count).map(|_| (G1Projective::generator() * random.scalar()).to_affine()).collect();
        if count > 6 {
            points[1] = points[0];
            points[2] = -points[0];
            points[3] = G1Affine::identity();
        }
        let mut sum = G1Projective::identity();
        for (point, scalar) in points.iter().zip(&scalars) {
            sum += point * scalar;
        }
        let points: Vec<Vec<u8>> = points.iter().map(|p| p.to_compressed().to_vec()).collect();
        let scalars: Vec<Vec<u8>> = scalars.iter().map(|k| big_endian(k).to_vec()).collect();
        out.case(
            "msm_G1",
            &[("points", list(&points)), ("scalars", list(&scalars))],
            quoted(&G1Affine::from(sum).to_compressed()),
        );
    }
}

/// The twelve numbers of the pairing by `blst`, from the lowest coefficient of each step of the
/// tower up.
fn pairings(random: &mut Random, out: &mut Writer) {
    for _ in 0..20 {
        let g1 = G1Affine::from(G1Projective::generator() * random.scalar()).to_compressed();
        let g2 = G2Affine::from(G2Projective::generator() * random.scalar()).to_compressed();
        let mut bytes = Vec::new();
        unsafe {
            let (mut p, mut q) = (blst_p1_affine::default(), blst_p2_affine::default());
            assert!(is_ok(blst_p1_uncompress(&mut p, g1.as_ptr())));
            assert!(is_ok(blst_p2_uncompress(&mut q, g2.as_ptr())));
            let (mut looped, mut value) = (blst_fp12::default(), blst_fp12::default());
            blst_miller_loop(&mut looped, &q, &p);
            blst_final_exp(&mut value, &looped);
            for six in &value.fp6 {
                for two in &six.fp2 {
                    for one in &two.fp {
                        let mut number = [0; 48];
                        blst_bendian_from_fp(number.as_mut_ptr(), one);
                        bytes.extend(number);
                    }
                }
            }
        }
        out.case("pairing", &[("g1", quoted(&g1)), ("g2", quoted(&g2))], quoted(&bytes));
    }
}

fn main() {
    let folder = std::env::args().nth(1).expect("usage: oracle FOLDER");
    let mut out = Writer { folder, count: 0 };
    let mut random = Random(20261221);
    verify(&mut random, &mut out);
    aggregates(&mut random, &mut out);
    reading(&mut random, &mut out);
    hashing(&mut random, &mut out);
    arithmetic(&mut random, &mut out);
    pairings(&mut random, &mut out);
    println!("{} cases, with the answers of blst 0.3.17 and bls12_381 0.9.2", out.count);
}
