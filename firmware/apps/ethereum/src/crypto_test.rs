//! Public fixed-vector tests only. No wallet or host-controlled signing API.
use k256::ecdsa::{SigningKey, signature::hazmat::PrehashVerifier};
use sha3::{Digest, Keccak256};

pub fn keccak_test() -> bool {
    let expected = [0xc5,0xd2,0x46,0x01,0x86,0xf7,0x23,0x3c,0x92,0x7e,0x7d,0xb2,0xdc,0xc7,0x03,0xc0,0xe5,0x00,0xb6,0x53,0xca,0x82,0x27,0x3b,0x7b,0xfa,0xd8,0x04,0x5d,0x85,0xa4,0x70];
    Keccak256::digest(b"")[..] == expected
}

pub fn curve_test() -> bool {
    // Public scalar 1: generator point and Ethereum address are known constants.
    // Never fund this key or use it for a wallet.
    let mut fixture = [0u8; 32];
    fixture[31] = 1;
    let Ok(key) = SigningKey::from_slice(&fixture) else { return false; };
    let point = key.verifying_key().to_encoded_point(false);
    let hash = Keccak256::digest(&point.as_bytes()[1..]);
    let expected = [0x7e,0x5f,0x45,0x52,0x09,0x1a,0x69,0x12,0x5d,0x5d,0xfc,0xb7,0xb8,0xc2,0x65,0x90,0x29,0x39,0x5b,0xdf];
    if hash[12..] != expected { return false; }
    // Fixed public message; this is a round-trip test, not a signature KAT.
    let digest = Keccak256::digest(b"BaoBAB public crypto self-test");
    let Ok((sig, recovery)) = key.sign_prehash_recoverable(&digest) else { return false; };
    if sig.normalize_s().is_some() || key.verifying_key().verify_prehash(&digest, &sig).is_err() { return false; }
    let Ok(recovered) = k256::ecdsa::VerifyingKey::recover_from_prehash(&digest, &sig, recovery) else { return false; };
    let wrong = Keccak256::digest(b"BaoBAB wrong message");
    recovered == *key.verifying_key() && recovered.verify_prehash(&wrong, &sig).is_err()
}

#[cfg(test)]
mod tests {
    #[test] fn keccak_known_answer() { assert!(super::keccak_test()); }
    #[test] fn curve_address_and_roundtrip() { assert!(super::curve_test()); }
}
