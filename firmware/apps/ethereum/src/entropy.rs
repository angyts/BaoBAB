//! Wallet entropy adapter and diagnostic probes for the pinned Xous TRNG service.
//! No random values leave this module. This is not entropy certification.
#[cfg(feature = "debug-tools")]
pub fn probe(names: &xous_names::XousNames, cached: &mut Option<xous::CID>) -> bool {
    log::info!("TRNG probe: requesting existing Xous service");
    let cid = match *cached {
        Some(cid) => cid,
        None => match names.request_connection("_TRNG manager_") {
            Ok(cid) => { *cached = Some(cid); cid }
            Err(_) => { log::warn!("TRNG service unavailable"); return false; }
        }
    };
    // Pinned imports/getrandom/src/xous.rs: opcode 0, count 2, Scalar2 reply.
    // Eight bounded calls, 64 bytes total; discard all values.
    for round in 0..8 {
        match xous::send_message(cid, xous::Message::new_blocking_scalar(0, 2, 0, 0, 0)) {
            Ok(xous::Result::Scalar2(_, _)) => {},
            _ => { log::warn!("TRNG request failed at round {}", round); return false; }
        }
    }
    log::info!("TRNG probe passed: 8 replies, 64 bytes requested and discarded");
    true
}

 
/// Diagnostic samples are discarded and must never become wallet entropy.
/// Timing includes IPC, hashing and counters, but excludes summary logging.
#[cfg(feature = "debug-tools")]
pub fn benchmark(names: &xous_names::XousNames, cached: &mut Option<xous::CID>, timer: &ticktimer::Ticktimer) -> bool {
    use sha2::{Digest, Sha256};
    let cid = match *cached {
        Some(cid) => cid,
        None => match names.request_connection("_TRNG manager_") {
            Ok(cid) => { *cached = Some(cid); cid }
            Err(_) => { log::warn!("TRNG service unavailable"); return false; }
        }
    };
    const ROUNDS: usize = 4;
    const CALLS: usize = 1024;
    let mut previous: Option<u32> = None;
    let mut total_ms = 0u64;
    let mut suspicious = false;
    log::info!("TRNG benchmark: {} batches, {} calls each; disposable samples only", ROUNDS, CALLS);
    for batch in 0..ROUNDS {
        let mut hash = Sha256::new();
        let mut ones = 0u32;
        let mut repeats = 0u32;
        let mut extreme = 0u32;
        let mut max_ms = 0u64;
        let start = timer.elapsed_ms();
        for _ in 0..CALLS {
            let before = timer.elapsed_ms();
            let response = xous::send_message(cid, xous::Message::new_blocking_scalar(0, 2, 0, 0, 0));
            max_ms = max_ms.max(timer.elapsed_ms().saturating_sub(before));
            let (lo, hi) = match response {
                Ok(xous::Result::Scalar2(lo, hi)) => (lo as u32, hi as u32),
                _ => { log::warn!("TRNG benchmark IPC failure in batch {}", batch + 1); return false; }
            };
            for word in [lo, hi] {
                hash.update(word.to_le_bytes());
                ones += word.count_ones();
                if previous == Some(word) { repeats += 1; }
                if word == 0 || word == u32::MAX { extreme += 1; }
                previous = Some(word);
            }
        }
        let elapsed = timer.elapsed_ms().saturating_sub(start);
        total_ms += elapsed;
        let digest = hash.finalize();
        let fingerprint = u64::from_be_bytes(digest[..8].try_into().unwrap());
        let rate = if elapsed > 0 { (CALLS as u64 * 8 * 1000) / elapsed } else { 0 };
        // Gross sanity flags, not calibrated entropy tests.
        let bad = repeats > 0 || extreme > 0 || !(29_491..=36_045).contains(&ones);
        suspicious |= bad;
        log::info!("TRNG batch={} bytes={} elapsed_ms={} bytes_per_sec={} max_ipc_ms={} ones={}/65536 repeats={} extreme={} fingerprint={:016x} suspicious={}", batch + 1, CALLS * 8, elapsed, rate, max_ms, ones, repeats, extreme, fingerprint, bad);
    }
    log::info!("TRNG benchmark complete bytes={} elapsed_ms={} suspicious={}", ROUNDS * CALLS * 8, total_ms, suspicious);
    !suspicious
}

/// Fill exactly 256 bits using the authorized Xous random service.
/// On failure the caller's buffer is cleared; no partial success is returned.
/// This is a transport adapter, not a claim of entropy-source qualification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntropyError {
    ServiceUnavailable,
    InvalidReply,
}

pub fn fill_wallet_entropy(
    names: &xous_names::XousNames,
    cached: &mut Option<xous::CID>,
    output: &mut [u8; 32],
) -> Result<(), EntropyError> {
    output.fill(0);
    let cid = match *cached {
        Some(cid) => cid,
        None => {
            let cid = names.request_connection("_TRNG manager_")
                .map_err(|_| EntropyError::ServiceUnavailable)?;
            *cached = Some(cid);
            cid
        }
    };
    for chunk in output.chunks_exact_mut(8) {
        match xous::send_message(cid, xous::Message::new_blocking_scalar(0, 2, 0, 0, 0)) {
            Ok(xous::Result::Scalar2(lo, hi)) => {
                chunk[..4].copy_from_slice(&(lo as u32).to_le_bytes());
                chunk[4..].copy_from_slice(&(hi as u32).to_le_bytes());
            }
            _ => {
                output.fill(0);
                return Err(EntropyError::InvalidReply);
            }
        }
    }
    Ok(())
}
