#![no_std]
#![forbid(unsafe_code)]

//! Hardware-independent types for the BaoBaB trusted crypto service.
//!
//! This crate deliberately contains no key material, signing implementation,
//! storage backend, Xous IPC identity logic, or authorization bypass. It is
//! safe to share between clients and the future trusted service. The service,
//! not the client, must enforce every permission and network restriction.

/// Supported developer-only transaction networks.
///
/// Mainnet variants are intentionally absent from this API.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DeveloperNetwork {
    BitcoinTestnet4 = 1,
    EthereumSepolia = 2,
}

impl DeveloperNetwork {
    /// EVM chain ID. Bitcoin networks do not use EVM chain IDs.
    pub const fn evm_chain_id(self) -> Option<u64> {
        match self {
            Self::BitcoinTestnet4 => None,
            Self::EthereumSepolia => Some(ETHEREUM_SEPOLIA_CHAIN_ID),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::BitcoinTestnet4 => "bitcoin-testnet4",
            Self::EthereumSepolia => "ethereum-sepolia",
        }
    }
}

/// Ethereum Sepolia chain ID (EIP-155).
pub const ETHEREUM_SEPOLIA_CHAIN_ID: u64 = 11_155_111;

/// Bitcoin Testnet4 address parameters.
///
/// Testnet4 uses the shared Bitcoin test-network Base58 version bytes and
/// Bech32 human-readable prefix. The network identity must still be kept as
/// Testnet4 in transaction policy; prefixes alone cannot distinguish all
/// Bitcoin test networks.
pub const BITCOIN_TESTNET4_BECH32_HRP: &str = "tb";
pub const BITCOIN_TESTNET4_P2PKH_VERSION: u8 = 0x6f;
pub const BITCOIN_TESTNET4_P2SH_VERSION: u8 = 0xc4;

/// Developer transaction key purpose. These keys are never firmware-signing
/// keys, application-publisher keys, device-attestation keys, or production
/// wallet keys.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DeveloperKeyPurpose {
    BitcoinTestnet4 = 1,
    EthereumSepolia = 2,
}

/// The only key origin enabled for the initial device-only milestone.
///
/// Raw private-key import/export is deliberately not represented here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DeveloperKeyOrigin {
    GeneratedOnDevice = 1,
}

/// Curve used by both initial transaction profiles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum SigningCurve {
    Secp256k1 = 1,
}

/// Initial Bitcoin transaction format.
///
/// PSBT parsing and script validation must happen inside the trusted signer;
/// the client-provided display summary is never an authorization source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum BitcoinSigningProfile {
    NativeSegwitV0P2wpkh = 1,
}

/// Initial Ethereum transaction format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum EthereumSigningProfile {
    Eip1559Type2 = 1,
}

/// Opaque handle to a key held by the trusted device key service.
///
/// The numeric identifier is not a private key and must not be accepted as
/// proof of authorization. Handles are scoped to the device and service.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeveloperKeyHandle(u32);

impl DeveloperKeyHandle {
    /// Construct a handle only inside trusted service implementation.
    pub(crate) const fn new(service_id: u32) -> Self {
        Self(service_id)
    }

    /// Non-secret identifier for logs and UI. Never use as an authorization
    /// credential or as a key derivation input.
    pub const fn opaque_id(self) -> u32 {
        self.0
    }
}

/// Public metadata for a device-resident developer key. No secret bytes are
/// represented by this type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeveloperKeyMetadata {
    pub handle: DeveloperKeyHandle,
    pub network: DeveloperNetwork,
    pub purpose: DeveloperKeyPurpose,
    pub curve: SigningCurve,
    pub origin: DeveloperKeyOrigin,
}

/// Device key lifecycle states exposed to clients.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum DeveloperKeyState {
    NotProvisioned = 0,
    Ready = 1,
    Locked = 2,
    StorageUnavailable = 3,
    EntropyUnavailable = 4,
    Faulted = 5,
}

/// Stable errors suitable for bounded IPC responses and diagnostic reports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum CryptoServiceError {
    NotProvisioned = 1,
    PermissionDenied = 2,
    UserPresenceRequired = 3,
    UserDeclined = 4,
    SessionExpired = 5,
    UnsupportedNetwork = 6,
    NetworkMismatch = 7,
    UnsupportedTransaction = 8,
    InvalidTransaction = 9,
    InvalidKeyHandle = 10,
    KeyStorageUnavailable = 11,
    EntropyUnavailable = 12,
    BackendUnavailable = 13,
    HardwareTimeout = 14,
    HardwareFault = 15,
    SignatureVerificationFailed = 16,
    ResourceBusy = 17,
    InternalError = 18,
}

/// Initial development signing policy.
///
/// This is a policy description, not a client-side access-control mechanism.
/// The trusted service must independently authenticate the IPC caller, read
/// the immutable boot/kernel policy, verify physical user presence, and apply
/// the restrictions before using a key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DeveloperSigningPolicy {
    /// Must be true only in a development firmware configuration established
    /// by the trusted boot/kernel policy, never by an application setting.
    pub development_build: bool,
    /// Global developer signing feature gate.
    pub developer_signing_enabled: bool,
    /// Whether the current physical-presence approval is valid and unexpired.
    pub physical_approval_active: bool,
}

impl DeveloperSigningPolicy {
    /// True only when the trusted service has established all three policy
    /// conditions. The caller identity check is deliberately separate.
    pub const fn permits_developer_signing(self) -> bool {
        self.development_build
            && self.developer_signing_enabled
            && self.physical_approval_active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_two_test_networks_are_defined() {
        assert_eq!(DeveloperNetwork::BitcoinTestnet4.name(), "bitcoin-testnet4");
        assert_eq!(DeveloperNetwork::EthereumSepolia.evm_chain_id(), Some(11_155_111));
        assert_eq!(DeveloperNetwork::BitcoinTestnet4.evm_chain_id(), None);
    }

    #[test]
    fn bitcoin_testnet4_address_parameters_are_test_network_values() {
        assert_eq!(BITCOIN_TESTNET4_BECH32_HRP, "tb");
        assert_eq!(BITCOIN_TESTNET4_P2PKH_VERSION, 0x6f);
        assert_eq!(BITCOIN_TESTNET4_P2SH_VERSION, 0xc4);
    }

    #[test]
    fn developer_signing_requires_all_global_conditions() {
        let allowed = DeveloperSigningPolicy {
            development_build: true,
            developer_signing_enabled: true,
            physical_approval_active: true,
        };
        assert!(allowed.permits_developer_signing());

        let production = DeveloperSigningPolicy { development_build: false, ..allowed };
        assert!(!production.permits_developer_signing());

        let disabled = DeveloperSigningPolicy { developer_signing_enabled: false, ..allowed };
        assert!(!disabled.permits_developer_signing());

        let no_presence = DeveloperSigningPolicy { physical_approval_active: false, ..allowed };
        assert!(!no_presence.permits_developer_signing());
    }

    #[test]
    fn handles_are_opaque_non_secret_identifiers() {
        let handle = DeveloperKeyHandle::new(7);
        assert_eq!(handle.opaque_id(), 7);
        assert_ne!(handle.opaque_id(), 0);
    }
}
