//! Pure wallet derivation; no hardware access, logging or persistent storage.
use bip32::{DerivationPath, XPrv};
use bip39::{Language, Mnemonic};
use sha3::{Digest, Keccak256};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalletCryptoError {
    Mnemonic,
    Derivation,
}

pub fn mnemonic(entropy: &[u8; 32]) -> Result<Mnemonic, WalletCryptoError> {
    Mnemonic::from_entropy_in(Language::English, entropy)
        .map_err(|_| WalletCryptoError::Mnemonic)
}

pub fn address(words: &Mnemonic) -> Result<[u8; 20], WalletCryptoError> {
    // RAII: like a C cleanup handler, Zeroizing clears the seed on drop.
    let seed = Zeroizing::new(words.to_seed_normalized(""));
    let path: DerivationPath = "m/44'/60'/0'/0/0".parse()
        .map_err(|_| WalletCryptoError::Derivation)?;
    let child = XPrv::derive_from_path(&seed[..], &path)
        .map_err(|_| WalletCryptoError::Derivation)?;
    let public = child.private_key().verifying_key().to_encoded_point(false);
    let hash = Keccak256::digest(&public.as_bytes()[1..]);
    let mut result = [0u8; 20];
    result.copy_from_slice(&hash[12..]);
    Ok(result)
}

/// EIP-55 checksummed ASCII address, including the 0x prefix.
pub fn checksum_address(address: &[u8; 20]) -> [u8; 42] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = [0u8; 42];
    result[..2].copy_from_slice(b"0x");
    for (i, byte) in address.iter().enumerate() {
        result[2 + i * 2] = HEX[(byte >> 4) as usize];
        result[3 + i * 2] = HEX[(byte & 15) as usize];
    }
    let hash = Keccak256::digest(&result[2..]);
    for i in 0..40 {
        let nibble = if i % 2 == 0 { hash[i / 2] >> 4 } else { hash[i / 2] & 15 };
        if nibble >= 8 {
            result[i + 2] = result[i + 2].to_ascii_uppercase();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_zero_entropy_mnemonic() {
        let words = mnemonic(&[0; 32]).unwrap();
        assert_eq!(words.words().count(), 24);
        assert!(words.words().take(23).all(|w| w == "abandon"));
        assert_eq!(words.words().last(), Some("art"));
    }

    #[test]
    fn public_hardhat_address() {
        // Public development fixture. Never fund or use as a real wallet.
        let words = Mnemonic::parse_in_normalized(Language::English,
            "test test test test test test test test test test test junk").unwrap();
        assert_eq!(&checksum_address(&address(&words).unwrap()),
            b"0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266");
    }

    #[test]
    fn eip55_vector() {
        let bytes = [0x52,0x90,0x84,0x00,0x09,0x85,0x27,0x88,0x6e,0x0f,
            0x70,0x30,0x06,0x98,0x57,0xd2,0xe4,0x16,0x9e,0xe7];
        assert_eq!(&checksum_address(&bytes), b"0x52908400098527886E0F7030069857D2E4169EE7");
    }
}

#[cfg(feature = "debug-tools")]
pub fn public_self_test() -> bool {
    let Ok(words) = mnemonic(&[0;32]) else { return false; };
    if words.words().count() != 24 || !words.words().take(23).all(|w| w == "abandon")
        || words.words().last() != Some("art") { return false; }
    let Ok(fixture) = Mnemonic::parse_in_normalized(Language::English,
        "test test test test test test test test test test test junk") else { return false; };
    let Ok(addr) = address(&fixture) else { return false; };
    &checksum_address(&addr) == b"0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"
}

/// Recover the original 256-bit entropy from a checksum-valid English mnemonic.
/// Input must originate from the trusted local recovery UI, never USB.
pub fn restore_entropy(words: &str) -> Result<Zeroizing<[u8;32]>, WalletCryptoError> {
    let mnemonic = Mnemonic::parse_in_normalized(Language::English, words)
        .map_err(|_| WalletCryptoError::Mnemonic)?;
    if mnemonic.words().count() != 24 { return Err(WalletCryptoError::Mnemonic); }
    let entropy = Zeroizing::new(mnemonic.to_entropy_array());
    if entropy.1 != 32 { return Err(WalletCryptoError::Mnemonic); }
    let mut root = Zeroizing::new([0u8;32]);
    root.copy_from_slice(&entropy.0[..32]);
    Ok(root)
}
