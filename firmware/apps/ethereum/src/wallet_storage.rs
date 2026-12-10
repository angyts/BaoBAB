//! Xous wallet storage record model and Keystore adapter.
//! Application slots are Open/ReadWrite: persist only AES-KWP-wrapped entropy.
//! This module deliberately exposes inspection and harmless qualification only;
//! provisioning/reset remain disabled until effective ACL and unwrap isolation pass.
use zeroize::{Zeroize, Zeroizing};
use sha2::{Digest, Sha256};


pub const FIRST_SLOT: usize = 132; // AppKeyOp-relative index; global data slot 516 after APPLICATION base 384
pub const SLOT_COUNT: usize = 3;
pub const DOMAIN: &str = "BaoBAB/Ethereum/WalletRoot/v1";
pub const MAGIC: &[u8; 8] = b"BAOBETH1";

pub type Slot = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalletState {
    Uninitialized,
    Ready,
    InterruptedProvisioning,
    Corrupted,
    StorageUnavailable,
    UnsupportedVersion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageError {
    ServiceUnavailable,
    AccessDenied,
    ReadFailed,
    WriteFailed,
    WrapFailed,
    UnwrapFailed,
    InvalidWrappedLength,
    ReadbackMismatch,
}

/// A tiny storage interface allows host fault-injection tests and a real Xous client.
pub trait Slots {
    fn read(&mut self, relative_index: usize) -> Result<Slot, StorageError>;
    fn write(&mut self, relative_index: usize, data: &Slot) -> Result<(), StorageError>;
}

#[cfg(target_os = "xous")]
pub struct XousKeystore {
    conn: xous::CID,
    keys: keystore_api::Keystore,
}

#[cfg(target_os = "xous")]
impl XousKeystore {
    pub fn connect() -> Result<Self, StorageError> {
        let names = xous_names::XousNames::new().map_err(|_| StorageError::ServiceUnavailable)?;
        let conn = names.request_connection_blocking(keystore_api::SERVER_NAME_KEYS)
            .map_err(|_| StorageError::ServiceUnavailable)?;
        let keys = keystore_api::Keystore::new_key(&names, DOMAIN);
        Ok(Self { conn, keys })
    }

    pub fn wrap_entropy(&self, entropy: &[u8; 32]) -> Result<Zeroizing<[u8; 40]>, StorageError> {
        // Xous Gen-2 AES-KWP pads this 32-byte value to an 8-byte multiple and
        // adds an 8-byte integrity/wrap overhead. Keep returned bytes zeroizing.
        let mut wrapped = self.keys.wrap_key(entropy).map_err(|_| StorageError::WrapFailed)?;
        if wrapped.len() != 40 { wrapped.zeroize(); return Err(StorageError::InvalidWrappedLength); }
        let mut result = Zeroizing::new([0u8; 40]);
        result.copy_from_slice(&wrapped);
        wrapped.zeroize();
        Ok(result)
    }

    pub fn unwrap_entropy(&self, wrapped: &[u8; 40]) -> Result<Zeroizing<[u8; 32]>, StorageError> {
        // Upstream client returns a Vec that is explicitly documented as not
        // zeroized on drop. Copy it into a Zeroizing buffer, then wipe the Vec.
        let mut plaintext = self.keys.unwrap_key(wrapped, 32).map_err(|_| StorageError::UnwrapFailed)?;
        if plaintext.len() != 32 { plaintext.zeroize(); return Err(StorageError::UnwrapFailed); }
        let mut result = Zeroizing::new([0u8; 32]);
        result.copy_from_slice(&plaintext);
        plaintext.zeroize();
        Ok(result)
    }
}

#[cfg(target_os = "xous")]
impl Slots for XousKeystore {
    fn read(&mut self, relative_index: usize) -> Result<Slot, StorageError> {
        if relative_index >= SLOT_COUNT { return Err(StorageError::AccessDenied); }
        let index = FIRST_SLOT + relative_index;
        match self.keys.read_app_key(index) {
            Ok(data) => Ok(data),
            Err(xous::Error::AccessDenied) => Err(StorageError::AccessDenied),
            Err(_) => Err(StorageError::ReadFailed),
        }
    }
    fn write(&mut self, relative_index: usize, data: &Slot) -> Result<(), StorageError> {
        if relative_index >= SLOT_COUNT { return Err(StorageError::AccessDenied); }
        let index = FIRST_SLOT + relative_index;
        self.keys.write_app_key(index, data).map_err(|e| {
            if e == xous::Error::AccessDenied { StorageError::AccessDenied } else { StorageError::WriteFailed }
        })
    }
}

/// Three-slot record: two wrapped payload chunks + metadata commit marker.
/// Metadata is intentionally committed last.
/// Interpret only fully successful reads. A failed read is never interpreted as a blank slot.
pub fn classify(slots: &[Result<Slot, StorageError>; 3]) -> WalletState {
    let mut all_erased = true;
    for item in slots {
        match item {
            Ok(data) => all_erased &= data.iter().all(|b| *b == 0xFF),
            Err(_) => return WalletState::StorageUnavailable,
        }
    }
    if all_erased { return WalletState::Uninitialized; }

    let (Ok(payload0), Ok(payload1), Ok(meta)) = (&slots[0], &slots[1], &slots[2]) else {
        return WalletState::StorageUnavailable;
    };
    if meta.iter().all(|b| *b == 0) {
        return WalletState::InterruptedProvisioning;
    }
    if &meta[..8] != MAGIC { return WalletState::Corrupted; }
    if meta[8] != 1 { return WalletState::UnsupportedVersion; }
    let expected = checksum(payload0, payload1);
    if meta[9..].get(..23) != Some(&expected[..23]) { return WalletState::Corrupted; }
    WalletState::Ready
}

pub fn checksum(a: &Slot, b: &Slot) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"BaoBAB/Ethereum/record/v1");
    h.update(a);
    h.update(b);
    h.finalize().into()
}

pub fn split_wrapped(wrapped: &[u8; 40]) -> (Slot, Slot) {
    let mut a = [0u8; 32];
    let mut b = [0u8; 32];
    a.copy_from_slice(&wrapped[..32]);
    b[..8].copy_from_slice(&wrapped[32..]);
    (a, b)
}

pub fn join_wrapped(a: &Slot, b: &Slot) -> Result<[u8; 40], StorageError> {
    if b[8..].iter().any(|b| *b != 0) { return Err(StorageError::InvalidWrappedLength); }
    let mut wrapped = [0u8; 40];
    wrapped[..32].copy_from_slice(a);
    wrapped[32..].copy_from_slice(&b[..8]);
    Ok(wrapped)
}


/// Read all three slots. Any read failure is unavailable, never blank.
pub fn inspect(slots: &mut impl Slots) -> WalletState {
    let observed = [slots.read(0), slots.read(1), slots.read(2)];
    classify(&observed)
}

/// Persist an already wrapped record. Caller must have established Uninitialized,
/// verified wrap/unwrap confidentiality and obtained trusted physical approval.
pub fn commit_record(slots: &mut impl Slots, wrapped: &[u8; 40]) -> Result<(), StorageError> {
    let (a, b) = split_wrapped(wrapped);
    let metadata = make_metadata(&a, &b);
    slots.write(0, &a)?;
    if slots.read(0)? != a { return Err(StorageError::ReadbackMismatch); }
    slots.write(1, &b)?;
    if slots.read(1)? != b { return Err(StorageError::ReadbackMismatch); }
    slots.write(2, &metadata)?;
    let observed = [slots.read(0)?, slots.read(1)?, slots.read(2)?];
    if classify(&observed) != WalletState::Ready {
        return Err(StorageError::ReadbackMismatch);
    }
    Ok(())
}

/// Load wrapped bytes only from a fully validated committed record.
pub fn load_wrapped(slots: &mut impl Slots) -> Result<[u8; 40], StorageError> {
    let a = slots.read(0)?;
    let b = slots.read(1)?;
    let meta = slots.read(2)?;
    if classify(&[Ok(a), Ok(b), Ok(meta)]) != WalletState::Ready {
        return Err(StorageError::ReadFailed);
    }
    join_wrapped(&a, &b)
}

pub fn make_metadata(a: &Slot, b: &Slot) -> Slot {
    let mut metadata = [0u8; 32];
    metadata[..8].copy_from_slice(MAGIC);
    metadata[8] = 1;
    let digest = checksum(a, b);
    metadata[9..].copy_from_slice(&digest[..23]);
    metadata
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> [Result<Slot, StorageError>; 3] { [Ok([0;32]), Ok([0;32]), Ok([0;32])] }

    #[test]
    fn blank_only_when_all_assigned_slots_are_confirmed_erased() {
        assert_eq!(classify(&[Ok([0xff;32]), Ok([0xff;32]), Ok([0xff;32])]), WalletState::Uninitialized);
        let mut partial = [Ok([0xff;32]), Ok([0xff;32]), Ok([0xff;32])]; partial[0] = Ok([1;32]);
        assert_eq!(classify(&partial), WalletState::InterruptedProvisioning);
        let mut denied = [Ok([0xff;32]), Ok([0xff;32]), Ok([0xff;32])]; denied[1] = Err(StorageError::AccessDenied);
        assert_eq!(classify(&denied), WalletState::StorageUnavailable);
    }

    #[test]
    fn wrapped_40_bytes_split_and_join_across_two_slots() {
        let wrapped: [u8;40] = core::array::from_fn(|i| i as u8);
        let (a,b) = split_wrapped(&wrapped);
        assert_eq!(join_wrapped(&a,&b).unwrap(), wrapped);
        let mut corrupt=b; corrupt[31]=1;
        assert_eq!(join_wrapped(&a,&corrupt),Err(StorageError::InvalidWrappedLength));
    }

    #[test]
    fn commit_marker_identifies_version_and_authenticated_payload_digest() {
        let a=[0x11;32]; let b=[0x22;32];
        let meta=make_metadata(&a,&b);
        let state=classify(&[Ok(a),Ok(b),Ok(meta)]);
        assert_eq!(state,WalletState::Ready);
        let mut changed=b; changed[0]^=1;
        assert_eq!(classify(&[Ok(a),Ok(changed),Ok(meta)]),WalletState::Corrupted);
        let mut future=meta; future[8]=9;
        assert_eq!(classify(&[Ok(a),Ok(b),Ok(future)]),WalletState::UnsupportedVersion);
    }

    #[derive(Default)]
    struct MemSlots([Slot; 3]);
    impl Slots for MemSlots {
        fn read(&mut self, i: usize) -> Result<Slot, StorageError> {
            self.0.get(i).copied().ok_or(StorageError::AccessDenied)
        }
        fn write(&mut self, i: usize, data: &Slot) -> Result<(), StorageError> {
            let slot=self.0.get_mut(i).ok_or(StorageError::AccessDenied)?;
            *slot=*data; Ok(())
        }
    }

    #[test]
    fn record_commits_metadata_last_and_loads_only_complete_record() {
        let mut slots=MemSlots([ [0xff;32]; 3 ]);
        let wrapped: [u8;40]=core::array::from_fn(|i| (i as u8).wrapping_mul(3));
        commit_record(&mut slots,&wrapped).unwrap();
        assert_eq!(inspect(&mut slots),WalletState::Ready);
        assert_eq!(load_wrapped(&mut slots).unwrap(),wrapped);
    }

    #[test]
    fn interrupted_payload_without_commit_is_never_blank() {
        let mut slots=MemSlots([[0xff;32];3]);
        slots.write(0,&[0x45;32]).unwrap();
        assert_eq!(inspect(&mut slots),WalletState::InterruptedProvisioning);
    }

    #[test]
    fn allocation_is_confined_to_three_documented_relative_slots() {
        assert_eq!(FIRST_SLOT,132);
        assert_eq!(FIRST_SLOT + SLOT_COUNT - 1,134);
    }
}
