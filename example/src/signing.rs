// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Signs with toy keys, and checks signatures one by one, added up and in a batch.

use bls12_381::{
    PublicKey, SecretKey, Signature, SignatureSet, fast_aggregate_verify, verify, verify_batch,
};
use std::io::{Write, stdout};
use std::process::ExitCode;

/// Real keys don't belong here: signing takes a time that depends on the key.
fn toy_key(number: u8) -> Option<SecretKey> {
    let mut bytes = [0; 32];
    bytes[31] = number;
    SecretKey::from_bytes(&bytes)
}

fn run() -> Option<bool> {
    let message = [7; 32];
    let mut keys: Vec<PublicKey> = Vec::new();
    let mut signatures: Vec<Signature> = Vec::new();
    let mut sets: Vec<SignatureSet> = Vec::new();
    for number in 1..4 {
        let secret = toy_key(number)?;
        let key = secret.public_key();
        let signature = secret.sign(&message);
        sets.push(SignatureSet::with_key(key, &message, &signature.to_bytes())?);
        keys.push(key);
        signatures.push(signature);
    }

    let (first, second) = (keys.first()?, keys.get(1)?);
    let one = signatures.first()?.to_bytes();
    let all = Signature::aggregate(&signatures).to_bytes();
    let good = [
        ("one signature", verify(first, &message, &one)),
        ("three, added up", fast_aggregate_verify(&keys, &message, &all)),
        ("three, in a batch", verify_batch(&sets)),
    ];
    let bad = [
        ("another key", verify(second, &message, &one)),
        ("another message", verify(first, b"no", &one)),
        ("a key too few", fast_aggregate_verify(keys.get(1..)?, &message, &all)),
    ];
    let mut fine = true;
    for (what, valid) in good {
        print(&format!("{what}: {valid}\n"));
        fine = fine && valid;
    }
    for (what, valid) in bad {
        print(&format!("{what}: {valid}\n"));
        fine = fine && !valid;
    }
    Some(fine)
}

/// Unlike `println!`, this doesn't panic if nobody reads the text.
fn print(text: &str) {
    let _ = stdout().write_all(text.as_bytes());
}

pub fn main() -> ExitCode {
    match run() {
        Some(true) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
