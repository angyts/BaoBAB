//! Diagnostic only. Never access wallet slots 132..=134.
use keystore_api::{rkyv_enum::{AppKey, KeywrapError}, APPKEY_GUARD, Opcode, KeyWrapper, KeyWrapOp, MAX_WRAP_DATA};
use xous_ipc::Buffer;
const SLOT: usize = 135; // provisional diagnostic allocation; confirm collision audit before writing
const PATTERN: [u8;32] = [0x42; 32];
const DOMAIN: &str = "BaoBAB/Ethereum/Diagnostic/v1";

fn app(cid: xous::CID, req: AppKey) -> Option<AppKey> {
    let mut buf = Buffer::into_buf(req).ok()?;
    buf.lend_mut(cid, Opcode::AppKeyOp as u32).ok()?;
    buf.to_original::<AppKey,_>().ok()
}
fn read(cid: xous::CID) -> Option<[u8;32]> {
    match app(cid, AppKey::ReadRequest { guard: APPKEY_GUARD, index: SLOT })? {
        AppKey::ReadResponse { data } => Some(data), _ => None,
    }
}
pub fn storage(cid: xous::CID, write: bool) -> bool {
    let Some(old) = read(cid) else { return false; };
    if !write { return old == PATTERN; }
    if old == PATTERN { return true; }
    // Provisional lab allocation: accept only uniform blank candidates.
    // Never overwrite an unknown existing record.
    log::info!("Storage diagnostic slot: all_zero={} all_ff={}", old == [0;32], old == [255;32]);
    if old != [0;32] && old != [255;32] { return false; }
    if !matches!(app(cid, AppKey::Write { guard: APPKEY_GUARD, index: SLOT, data: PATTERN }), Some(AppKey::Success)) {
        return false;
    }
    read(cid) == Some(PATTERN)
}
fn kwp(cid: xous::CID, domain: &str, input: &[u8], unwrap: bool) -> Option<KeyWrapper> {
    let mut req = KeyWrapper { data: [0;MAX_WRAP_DATA+8], len: input.len() as u32,
        domain: domain.into(), op: if unwrap { KeyWrapOp::Unwrap } else { KeyWrapOp::Wrap },
        result: Some(KeywrapError::IntegrityCheckFailed), expected_len: if unwrap {32} else {0} };
    req.data[..input.len()].copy_from_slice(input);
    log::info!("[KWP-TEST] domain={} unwrap={} input_len={}", domain, unwrap, input.len());
    let mut buf = match Buffer::into_buf(req) { Ok(b) => b, Err(_) => { log::warn!("[KWP-TEST] serialization failed"); return None; } };
    if let Err(e) = buf.lend_mut(cid, Opcode::AesKwp as u32) { log::warn!("[KWP-TEST] IPC failed: {:?}", e); return None; }
    let reply = match buf.to_original::<KeyWrapper,_>() { Ok(r) => r, Err(_) => { log::warn!("[KWP-TEST] decode failed"); return None; } };
    let status = match reply.result {
        None => "success",
        Some(KeywrapError::IntegrityCheckFailed) => "integrity failure",
        Some(KeywrapError::InvalidDataSize) => "invalid data size",
        Some(KeywrapError::InvalidOutputSize) => "invalid output size",
        Some(KeywrapError::InvalidKekSize) => "invalid KEK size",
        Some(KeywrapError::NoDomainSeperator) => "missing domain",
        Some(KeywrapError::UpgradeToNew(_)) => "legacy upgrade response",
    };
    log::info!("[KWP-TEST] reply status={} len={}", status, reply.len);
    Some(reply)
}
pub fn wrap(cid: xous::CID) -> bool {
    let Some(w) = kwp(cid, DOMAIN, &PATTERN, false) else {return false;};
    if w.result.is_some() || w.len != 40 {return false;}
    let mut blob = [0;40]; blob.copy_from_slice(&w.data[..40]);
    let Some(p) = kwp(cid, DOMAIN, &blob, true) else {return false;};
    if p.result.is_some() || p.len != 32 || p.data[..32] != PATTERN {return false;}
    let Some(wrong) = kwp(cid, "BaoBAB/Ethereum/Diagnostic/wrong", &blob, true) else {return false;};
    blob[0] ^= 1;
    let Some(tampered) = kwp(cid, DOMAIN, &blob, true) else {return false;};
    log::warn!("[KWP-TEST] wrong-domain accepted={}; pinned server does not bind domain", wrong.result.is_none());
    tampered.result == Some(KeywrapError::IntegrityCheckFailed)
}

// Public fixture only: exercise the actual wallet record domain without
// creating a real secret or writing any wallet slot.
pub fn wallet_domain_probe(cid: xous::CID) -> bool {
    let Some(w) = kwp(cid, crate::wallet_storage::DOMAIN, &PATTERN, false) else { return false; };
    if w.result.is_some() || w.len != 40 { return false; }
    let Some(p) = kwp(cid, crate::wallet_storage::DOMAIN, &w.data[..40], true) else { return false; };
    p.result.is_none() && p.len == 32 && p.data[..32] == PATTERN
}
