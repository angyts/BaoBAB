//! Debug-only availability probe for the pinned Xous TRNG service.
//! No random values leave this module. This is not entropy certification.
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
