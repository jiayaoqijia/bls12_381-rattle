// The vectors of ethereum/bls12-381-tests, those for the two functions that the
// consensus layer adds, and those that `tests/oracle` writes.

use crate::inputs::{answer, array, arrays, bytes, each, expect, same, slices};
use crate::tally::Tally;
use bls12_381::{
    Affine, Field, Fp, Fp2, G1Affine, G2Affine, PublicKey, Ring, Scalar, SecretKey, Signature,
    SignatureSet,
};
use json::Json;

/// The tag in RFC 9380, section J.10.1.
const TAG: &[u8] = b"QUUX-V01-CS02-with-BLS12381G2_XMD:SHA-256_SSWU_RO_";

pub fn run(folder: &str, tally: &mut Tally) {
    each(folder, "bls", tally, |handler, input, output| {
        case(handler, input, output)
    });
}

fn case(handler: &str, input: &Json, output: &Json) -> Option<Result<(), String>> {
    Some(match handler {
        "deserialization_G1" => {
            // Infinity is a point, though not a key.
            let point = match input.get("pubkey") {
                Some(key) => array(key).and_then(|key| Affine::<Fp>::from_bytes(&key)),
                None => None,
            };
            answer(Some(point.is_some()), output)
        }
        "deserialization_G2" => {
            let point = match input.get("signature") {
                Some(signature) => array(signature).and_then(|s| Signature::from_bytes(&s)),
                None => None,
            };
            answer(Some(point.is_some()), output)
        }
        "hash_to_G2" => hash_to_g2(input, output),
        "hash" => hash(input, output),
        "scalar_add" | "scalar_sub" | "scalar_mul" | "scalar_invert" => {
            same(scalar(handler, input).map(|k| k.to_bytes().to_vec()), output)
        }
        "add_G1" => same(add_g1(input).map(|p| p.to_bytes().to_vec()), output),
        "add_G2" => same(add_g2(input).map(|p| p.to_bytes().to_vec()), output),
        "multiply_G1" => same(multiply_g1(input).map(|p| p.to_bytes().to_vec()), output),
        "multiply_G2" => same(multiply_g2(input).map(|p| p.to_bytes().to_vec()), output),
        "msm_G1" => same(msm(input).map(|p| p.to_bytes().to_vec()), output),
        "pairing" => same(pairing(input), output),
        "sign" => sign(input, output),
        "aggregate" => {
            let sum = arrays(input).and_then(|list| bls12_381::aggregate(&list));
            same(sum.map(|sum| sum.to_vec()), output)
        }
        "eth_aggregate_pubkeys" => {
            let sum = keys(input).and_then(|keys| bls12_381::eth_aggregate_pubkeys(&keys));
            same(sum.map(|sum| sum.to_vec()), output)
        }
        "verify"
        | "fast_aggregate_verify"
        | "eth_fast_aggregate_verify"
        | "aggregate_verify"
        | "batch_verify" => both(handler, input, output),
        _ => return None,
    })
}

/// Checks the answer, and that no other message has a valid signature.
fn both(handler: &str, input: &Json, output: &Json) -> Result<(), String> {
    let ours = is_valid(handler, input, false) == Some(true);
    answer(Some(ours), output)?;
    // Without keys, the point at infinity signs every message.
    let has_keys = match input.get("pubkeys") {
        Some(list) => !list.items().is_empty(),
        None => true,
    };
    expect(
        !ours || !has_keys || is_valid(handler, input, true) == Some(false),
        "another message is valid too",
    )
}

fn keys(list: &Json) -> Option<Vec<PublicKey>> {
    let mut keys = Vec::new();
    for key in list.items() {
        keys.push(PublicKey::from_bytes(&array(key)?)?);
    }
    Some(keys)
}

/// Nothing if a key or a signature can't be read.
fn is_valid(handler: &str, input: &Json, changes_message: bool) -> Option<bool> {
    let mut messages = match input.get("messages") {
        Some(messages) => crate::inputs::all_bytes(messages)?,
        None => vec![bytes(input.get("message")?)?],
    };
    if changes_message && !messages.is_empty() {
        if messages[0].is_empty() {
            messages[0].push(0);
        } else {
            messages[0][0] ^= 1;
        }
    }
    let keys = match input.get("pubkeys") {
        Some(list) => keys(list)?,
        None => vec![PublicKey::from_bytes(&array(input.get("pubkey")?)?)?],
    };
    if handler == "batch_verify" {
        let signatures: Vec<[u8; 96]> = arrays(input.get("signatures")?)?;
        let mut sets = Vec::new();
        for i in 0..keys.len() {
            let message = <[u8; 32]>::try_from(messages[i].as_slice()).ok()?;
            sets.push(SignatureSet::new(&[keys[i]], &message, &signatures[i])?);
        }
        return Some(bls12_381::verify_batch(&sets));
    }
    let signature = array(input.get("signature")?)?;
    Some(match handler {
        "verify" => bls12_381::verify(&keys[0], &messages[0], &signature),
        "fast_aggregate_verify" => bls12_381::fast_aggregate_verify(&keys, &messages[0], &signature),
        "eth_fast_aggregate_verify" => {
            bls12_381::eth_fast_aggregate_verify(&keys, &messages[0], &signature)
        }
        _ => bls12_381::aggregate_verify(&keys, &slices(&messages), &signature),
    })
}

fn sign(input: &Json, output: &Json) -> Result<(), String> {
    let key = input.get("privkey").and_then(array);
    let message = input.get("message").and_then(bytes).ok_or("no message")?;
    let Some(key) = key.and_then(|key| SecretKey::from_bytes(&key)) else {
        return same(None, output);
    };
    let signature = key.sign(&message).to_bytes();
    expect(
        bls12_381::verify(&key.public_key(), &message, &signature),
        "its own signature is wrong",
    )?;
    same(Some(signature.to_vec()), output)
}

fn coordinate(value: Option<&Json>) -> Option<Fp2> {
    let text = value?.text()?;
    let comma = text.find(',')?;
    let half = |digits: &str| Fp::from_bytes(&array(&Json::Text(digits.to_string()))?);
    Some(Fp2 {
        c0: half(&text[..comma])?,
        c1: half(&text[comma + 1..])?,
    })
}

fn hash_to_g2(input: &Json, output: &Json) -> Result<(), String> {
    // The message is text, unlike all others.
    let message = match input.get("msg") {
        Some(Json::Text(message)) => message.as_str(),
        _ => "",
    };
    let x = coordinate(output.get("x")).ok_or("no x")?;
    let y = coordinate(output.get("y")).ok_or("no y")?;
    let expected: G2Affine = Affine { x, y };
    expect(
        bls12_381::hash_to_g2_affine(message.as_bytes(), TAG) == expected,
        "another point",
    )
}

fn hash(input: &Json, output: &Json) -> Result<(), String> {
    let message = input.get("message").and_then(bytes).ok_or("no message")?;
    let tag = input.get("tag").and_then(bytes).ok_or("no tag")?;
    let point = bls12_381::hash_to_g2_affine(&message, &tag);
    same(Some(point.to_bytes().to_vec()), output)
}

fn number(input: &Json, name: &str) -> Option<Scalar> {
    Scalar::from_bytes(&array(input.get(name)?)?)
}

fn scalar(handler: &str, input: &Json) -> Option<Scalar> {
    let a = number(input, "a")?;
    Some(match handler {
        "scalar_add" => a.add(&number(input, "b")?),
        "scalar_sub" => a.sub(&number(input, "b")?),
        "scalar_mul" => a.mul(&number(input, "b")?),
        _ => a.invert(),
    })
}

/// The sum, if all ways to add give the same.
fn add<F: Field>(a: Affine<F>, b: Affine<F>) -> Option<Affine<F>> {
    // The first point once more, with another z.
    let moved = a.to_jacobian().double().add(&a.neg().to_jacobian());
    let sum = moved.add_affine(&b);
    let other = moved.add(&b.to_jacobian());
    if sum.is_same(&other.to_affine()) && other.is_same(&bls12_381::sum(&[a, b])) {
        Some(sum.to_affine())
    } else {
        None
    }
}

fn add_g1(input: &Json) -> Option<G1Affine> {
    let a = G1Affine::from_bytes(&array(input.get("a")?)?)?;
    add(a, G1Affine::from_bytes(&array(input.get("b")?)?)?)
}

fn add_g2(input: &Json) -> Option<G2Affine> {
    let a = G2Affine::from_bytes(&array(input.get("a")?)?)?;
    add(a, G2Affine::from_bytes(&array(input.get("b")?)?)?)
}

/// By each way that there is to multiply.
fn multiply_g1(input: &Json) -> Option<G1Affine> {
    let point = G1Affine::from_compressed(&array(input.get("point")?)?)?;
    let k = number(input, "scalar")?;
    let plain = point.to_jacobian().mul(&k.number()).to_affine();
    if plain == point.to_jacobian().mul_fr(&k).to_affine() {
        Some(plain)
    } else {
        None
    }
}

fn multiply_g2(input: &Json) -> Option<G2Affine> {
    let point = G2Affine::from_compressed(&array(input.get("point")?)?)?;
    Some(point.to_jacobian().mul(&number(input, "scalar")?.number()).to_affine())
}

fn msm(input: &Json) -> Option<G1Affine> {
    let mut points = Vec::new();
    for bytes in arrays(input.get("points")?)? {
        points.push(G1Affine::from_compressed(&bytes)?);
    }
    let mut scalars = Vec::new();
    for bytes in arrays(input.get("scalars")?)? {
        scalars.push(Scalar::from_bytes(&bytes)?);
    }
    Some(bls12_381::msm(&points, &scalars).to_affine())
}

fn pairing(input: &Json) -> Option<Vec<u8>> {
    let p = G1Affine::from_compressed(&array(input.get("g1")?)?)?;
    let q = G2Affine::from_compressed(&array(input.get("g2")?)?)?;
    let value = bls12_381::pairing(&p, &q);
    let mut out = Vec::new();
    for six in [&value.c0, &value.c1] {
        for two in [&six.c0, &six.c1, &six.c2] {
            out.extend_from_slice(&two.c0.to_bytes());
            out.extend_from_slice(&two.c1.to_bytes());
        }
    }
    Some(out)
}
