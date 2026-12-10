//! Xous wallet storage record model and Keystore adapter.
//! Application slots are Open/ReadWrite: persist only AES-KWP-wrapped entropy.
//! This module deliberately exposes inspection and harmless qualification only;
//! provisioning/reset remain disabled until effective ACL and unwrap isolation pass.




#[cfg(all(target_os = "xous", feature = "debug-tools"))]
macro_rules! storage_trace { ($($arg:tt)*) => { log::info!($($arg)*) }; }
#[cfg(all(target_os = "xous", not(feature = "debug-tools")))]
macro_rules! storage_trace { ($($arg:tt)*) => {{}}; }

pub const FIRST_SLOT: usize = 132; // AppKeyOp-relative index; global data slot 516 after APPLICATION base 384
pub const SLOT_COUNT: usize = 3;
pub const DOMAIN: &str = "BaoBAB/Ethereum/WalletRoot/v1";
pub const MAGIC: &[u8; 8] = b"BAOBETH1";

pub type Slot = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalletState {
    BlankCandidate,
    Uninitialized,
    RecordPresent,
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
    QualificationRequired,
}

/// A tiny storage interface allows host fault-injection tests and a real Xous client.
pub trait Slots {
    fn read(&mut self, relative_index: usize) -> Result<Slot, StorageError>;
    fn write(&mut self, relative_index: usize, data: &Slot) -> Result<(), StorageError>;
}

// Pinned AppKey IPC adapter. Real wallet writes require qualification.
#[cfg(target_os = "xous")]
pub struct XousKeystore { conn: xous::CID }

#[cfg(target_os = "xous")]
impl XousKeystore {
    pub fn connect(names: &xous_names::XousNames) -> Result<Self, StorageError> {
        storage_trace!("[WALLET-STORAGE] connecting to Keystore");
        let conn = names.request_connection(keystore_api::SERVER_NAME_KEYS)
            .map_err(|_| StorageError::ServiceUnavailable)?;
        storage_trace!("[WALLET-STORAGE] connected");
        Ok(Self { conn })
    }
}

#[cfg(target_os = "xous")]
impl Slots for XousKeystore {
    fn read(&mut self, relative_index: usize) -> Result<Slot, StorageError> {
        use keystore_api::{rkyv_enum::AppKey, APPKEY_GUARD, Opcode};
        if relative_index >= SLOT_COUNT { return Err(StorageError::AccessDenied); }
        storage_trace!("[WALLET-STORAGE] read slot={}", FIRST_SLOT + relative_index);
        let request = AppKey::ReadRequest { guard: APPKEY_GUARD, index: FIRST_SLOT + relative_index };
        let mut buf = xous_ipc::Buffer::into_buf(request).map_err(|_| StorageError::ReadFailed)?;
        buf.lend_mut(self.conn, Opcode::AppKeyOp as u32).map_err(|_| StorageError::ReadFailed)?;
        match buf.to_original::<AppKey, _>().map_err(|_| StorageError::ReadFailed)? {
            AppKey::ReadResponse { data } => { storage_trace!("[WALLET-STORAGE] read OK slot={} len=32", FIRST_SLOT + relative_index); Ok(data) },
            AppKey::AccessDenied => Err(StorageError::AccessDenied),
            _ => Err(StorageError::ReadFailed),
        }
    }
    fn write(&mut self, index: usize, data: &Slot) -> Result<(), StorageError> {
        use keystore_api::{rkyv_enum::AppKey, APPKEY_GUARD, Opcode};
        if !EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED || index >= SLOT_COUNT { return Err(StorageError::AccessDenied); }
        storage_trace!("[WALLET-STORAGE] write slot={} len=32", FIRST_SLOT + index);
        let mut buf = xous_ipc::Buffer::into_buf(AppKey::Write {
            guard: APPKEY_GUARD, index: FIRST_SLOT + index, data: *data
        }).map_err(|_| StorageError::WriteFailed)?;
        buf.lend_mut(self.conn, Opcode::AppKeyOp as u32).map_err(|_| StorageError::WriteFailed)?;
        match buf.to_original::<AppKey,_>().map_err(|_| StorageError::WriteFailed)? {
            AppKey::Success => { storage_trace!("[WALLET-STORAGE] write acknowledged slot={}", FIRST_SLOT + index); Ok(()) }, AppKey::AccessDenied => Err(StorageError::AccessDenied),
            _ => Err(StorageError::WriteFailed),
        }
    }
}

/// Three-slot record: two wrapped payload chunks + metadata commit marker.
/// Metadata is intentionally committed last.
/// Interpret only fully successful reads. A failed read is never interpreted as a blank slot.
pub fn classify(slots: &[Result<Slot, StorageError>; 3]) -> WalletState {
    let mut all_erased = true;
    for item in slots {
        match item {
            Ok(data) => all_erased &= *data == [0;32],
            Err(_) => return WalletState::StorageUnavailable,
        }
    }
    if all_erased { return WalletState::BlankCandidate; }

    let (Ok(payload0), Ok(payload1), Ok(meta)) = (&slots[0], &slots[1], &slots[2]) else {
        return WalletState::StorageUnavailable;
    };
    if meta.iter().all(|b| *b == 0) {
        return WalletState::InterruptedProvisioning;
    }
    if &meta[..8] != MAGIC { return WalletState::Corrupted; }
    if meta[8] != 1 { return WalletState::UnsupportedVersion; }
    if join_wrapped(payload0, payload1).is_err() { return WalletState::Corrupted; }
    let expected = checksum(payload0, payload1);
    if meta[9..].get(..23) != Some(&expected[..23]) { return WalletState::Corrupted; }
    WalletState::RecordPresent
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
    #[cfg(all(target_os = "xous", feature = "debug-tools"))]
    for (i, item) in observed.iter().enumerate() {
        match item {
            Ok(data) => storage_trace!("[WALLET-STORAGE] slot={} all_zero={} all_ff={}", FIRST_SLOT+i, *data == [0;32], *data == [255;32]),
            Err(e) => storage_trace!("[WALLET-STORAGE] slot={} read error={:?}", FIRST_SLOT+i, e),
        }
    }
    let state = classify(&observed);
    #[cfg(all(target_os = "xous", feature = "debug-tools"))]
    storage_trace!("[WALLET-STORAGE] classified state={:?}", state);
    state
}

/// Persist an already wrapped record. Caller must have established Uninitialized,
/// verified wrap/unwrap confidentiality and obtained trusted physical approval.
fn commit_record(slots: &mut impl Slots, wrapped: &[u8; 40]) -> Result<(), StorageError> {
    if inspect(slots) != WalletState::BlankCandidate { return Err(StorageError::AccessDenied); }
    let (a, b) = split_wrapped(wrapped);
    let metadata = make_metadata(&a, &b);
    slots.write(0, &a)?;
    if slots.read(0)? != a { return Err(StorageError::ReadbackMismatch); }
    slots.write(1, &b)?;
    if slots.read(1)? != b { return Err(StorageError::ReadbackMismatch); }
    slots.write(2, &metadata)?;
    let observed = [slots.read(0)?, slots.read(1)?, slots.read(2)?];
    if observed != [a, b, metadata] || classify(&observed.map(Ok)) != WalletState::RecordPresent {
        return Err(StorageError::ReadbackMismatch);
    }
    Ok(())
}

/// Load wrapped bytes only from a fully validated committed record.
pub fn load_wrapped(slots: &mut impl Slots) -> Result<[u8; 40], StorageError> {
    let a = slots.read(0)?;
    let b = slots.read(1)?;
    let meta = slots.read(2)?;
    if classify(&[Ok(a), Ok(b), Ok(meta)]) != WalletState::RecordPresent {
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

    #[test]
    fn blank_only_when_all_assigned_slots_are_confirmed_erased() {
        assert_eq!(classify(&[Ok([0;32]), Ok([0;32]), Ok([0;32])]), WalletState::BlankCandidate);
        let mut partial = [Ok([0;32]), Ok([0;32]), Ok([0;32])]; partial[0] = Ok([1;32]);
        assert_eq!(classify(&partial), WalletState::InterruptedProvisioning);
        let mut denied = [Ok([0;32]), Ok([0;32]), Ok([0;32])]; denied[1] = Err(StorageError::AccessDenied);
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
    fn commit_marker_identifies_version_and_payload_checksum() {
        let a=[0x11;32]; let mut b=[0;32]; b[..8].fill(0x22);
        let meta=make_metadata(&a,&b);
        let state=classify(&[Ok(a),Ok(b),Ok(meta)]);
        assert_eq!(state,WalletState::RecordPresent);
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
        let mut slots=MemSlots([ [0;32]; 3 ]);
        let wrapped: [u8;40]=core::array::from_fn(|i| (i as u8).wrapping_mul(3));
        commit_record(&mut slots,&wrapped).unwrap();
        assert_eq!(inspect(&mut slots),WalletState::RecordPresent);
        assert_eq!(load_wrapped(&mut slots).unwrap(),wrapped);
    }

    #[test]
    fn interrupted_payload_without_commit_is_never_blank() {
        let mut slots=MemSlots([[0;32];3]);
        slots.write(0,&[0x45;32]).unwrap();
        assert_eq!(inspect(&mut slots),WalletState::InterruptedProvisioning);
    }

    #[test]
    fn existing_record_cannot_be_overwritten() {
        let mut slots=MemSlots([[0;32];3]);
        commit_record(&mut slots,&[0x42;40]).unwrap();
        assert_eq!(commit_record(&mut slots,&[0x43;40]),Err(StorageError::AccessDenied));
        assert_eq!(load_wrapped(&mut slots).unwrap(),[0x42;40]);
    }

    #[test]
    fn allocation_is_confined_to_three_documented_relative_slots() {
        assert_eq!(FIRST_SLOT,132);
        assert_eq!(FIRST_SLOT + SLOT_COUNT - 1,134);
    }
}

// Experimental testnet provisioning only. Release builds remain disabled.
// No runtime USB flag can bypass this.
// Owner-approved experimental testnet assumption; not confidentiality qualification.
pub const EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED: bool = cfg!(feature = "debug-tools");
pub fn provision_wrapped(store: &mut impl Slots, wrapped: &[u8; 40]) -> Result<(), StorageError> {
    if !EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED { return Err(StorageError::QualificationRequired); }
    commit_record(store, wrapped)
}

#[cfg(target_os = "xous")]
impl XousKeystore {
    fn transform(&self, input: &[u8], output: &mut [u8], unwrap: bool) -> Result<(), StorageError> {
        use keystore_api::{KeyWrapper, KeyWrapOp, MAX_WRAP_DATA, Opcode, rkyv_enum::KeywrapError};
        use zeroize::Zeroize;
        if !EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED { return Err(StorageError::QualificationRequired); }
        storage_trace!("[WALLET-KWP] begin unwrap={} input_len={} expected_output={}", unwrap, input.len(), output.len());
        let mut req = KeyWrapper { data: [0;MAX_WRAP_DATA+8], len: input.len() as u32,
            domain: DOMAIN.into(), op: if unwrap { KeyWrapOp::Unwrap } else { KeyWrapOp::Wrap },
            result: Some(KeywrapError::IntegrityCheckFailed), expected_len: if unwrap {32} else {0} };
        req.data[..input.len()].copy_from_slice(input);
        let mut buf = xous_ipc::Buffer::into_buf(req).map_err(|_| StorageError::WrapFailed)?;
        buf.lend_mut(self.conn, Opcode::AesKwp as u32).map_err(|_| StorageError::WrapFailed)?;
        let mut reply = buf.to_original::<KeyWrapper,_>().map_err(|_| StorageError::WrapFailed)?;
        storage_trace!("[WALLET-KWP] reply success={} len={}", reply.result.is_none(), reply.len);
        let valid = reply.result.is_none() && reply.len as usize == output.len();
        if valid { output.copy_from_slice(&reply.data[..output.len()]); }
        reply.data.zeroize();
        if valid { Ok(()) } else { Err(if unwrap {StorageError::UnwrapFailed} else {StorageError::WrapFailed}) }
    }
    pub fn save(&mut self, entropy: &[u8;32]) -> Result<(), StorageError> {
        storage_trace!("[WALLET-STORAGE] save begin");
        let mut wrapped = [0;40];
        self.transform(entropy, &mut wrapped, false)?;
        let mut check = zeroize::Zeroizing::new([0;32]);
        self.transform(&wrapped, &mut *check, true)?;
        if &*check != entropy { return Err(StorageError::ReadbackMismatch); }
        storage_trace!("[WALLET-STORAGE] wrap roundtrip verified; committing record");
        provision_wrapped(self, &wrapped)?;
        storage_trace!("[WALLET-STORAGE] commit readback verified; reloading");
        if &*self.load()? != entropy { return Err(StorageError::ReadbackMismatch); }
        storage_trace!("[WALLET-STORAGE] save and reload verified");
        Ok(())
    }
    pub fn load(&mut self) -> Result<zeroize::Zeroizing<[u8;32]>, StorageError> {
        storage_trace!("[WALLET-STORAGE] load begin");
        let wrapped = load_wrapped(self)?;
        storage_trace!("[WALLET-STORAGE] record checksum and layout verified");
        let mut entropy = zeroize::Zeroizing::new([0;32]);
        self.transform(&wrapped, &mut *entropy, true)?;
        Ok(entropy)
    }
}

/// Logical reset only, not a forensic erase guarantee. Caller must collect
/// three fresh physical approvals and recheck the record before calling.
#[cfg(target_os = "xous")]
pub(crate) fn logical_reset(store: &mut XousKeystore, expected: &[u8;40]) -> Result<(), StorageError> {
    if !EXPERIMENTAL_SEPOLIA_STORAGE_ENABLED { return Err(StorageError::QualificationRequired); }
    if &load_wrapped(store)? != expected { return Err(StorageError::ReadbackMismatch); }
    // Invalidate commit first; a power cut leaves an interrupted record.
    for index in [2, 0, 1] {
        store.write(index, &[0;32])?;
        if store.read(index)? != [0;32] { return Err(StorageError::ReadbackMismatch); }
    }
    if inspect(store) != WalletState::BlankCandidate { return Err(StorageError::ReadbackMismatch); }
    Ok(())
}
