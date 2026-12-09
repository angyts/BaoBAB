//! Public qualification fixtures; no MMIO or software fallback.
//! Expected zero-state permutation lanes from Keccak-f[1600] reference.
pub const ZERO_EXPECTED: [u64;25] = [
    0xf1258f7940e1dde7,0x84d5ccf933c0478a,0xd598261ea65aa9ee,
    0xbd1547306f80494d,0x8b284e056253d057,0xff97a42d7f8e6fd4,
    0x90fee5a0a44647c4,0x8c5bda0cd6192e76,0xad30a6f71b19059c,
    0x30935ab7d08ffc64,0xeb5aa93f2317d635,0xa9a6e6260d712103,
    0x81a57c16dbcf555f,0x43b831cd0347c826,0x01f22f1a11a5569f,
    0x05e5635a21d9ae61,0x64befef28cc970f2,0x613670957bc46611,
    0xb87c5a554fd00ecb,0x8c3ee88a1ccf32c8,0x940c7922ae3a2614,
    0x1841f924a2c509e4,0x16f53526e70465c2,0x75f644e97f30a13b,
    0xeaf1ff7b5ceca249,
];

/// Compare all 200 bytes, using canonical little-endian lane encoding.
/// The caller must independently establish hardware completion and ownership.
pub fn check_zero_output(output: &[u8;200]) -> bool {
    output.chunks_exact(8).zip(ZERO_EXPECTED.iter())
        .all(|(bytes, lane)| bytes == lane.to_le_bytes())
}

#[cfg(test)]
mod tests {
    #[test]
    fn checks_entire_state() {
        let mut output = [0u8;200];
        for (bytes,lane) in output.chunks_exact_mut(8).zip(super::ZERO_EXPECTED.iter()) {
            bytes.copy_from_slice(&lane.to_le_bytes());
        }
        assert!(super::check_zero_output(&output));
        output[199] ^= 1;
        assert!(!super::check_zero_output(&output));
    }
}

// Daric SDK drivers/Src/sce/hash.c (blob 8e7c50d34ae9f78295efbc7336734ce3d6440087).
// Pure transfer encoding only; the authorized owner must perform actual I/O.
pub fn encode_state(state: &[u8;200]) -> [u32;50] {
    let mut words = [0;50];
    for (i, lane) in state.chunks_exact(8).enumerate() {
        words[2*i] = u32::from_le_bytes(lane[4..8].try_into().unwrap());
        words[2*i+1] = u32::from_le_bytes(lane[..4].try_into().unwrap());
    }
    words
}
pub fn decode_state(words: &[u32;50]) -> [u8;200] {
    let mut state = [0;200];
    for (i, lane) in state.chunks_exact_mut(8).enumerate() {
        lane[..4].copy_from_slice(&words[2*i+1].to_le_bytes());
        lane[4..].copy_from_slice(&words[2*i].to_le_bytes());
    }
    state
}
#[cfg(test)]
#[test]
fn vendor_lane_order() {
    let state: [u8;200] = core::array::from_fn(|i| i as u8);
    let words = encode_state(&state);
    assert_eq!(words[0], 0x07060504);
    assert_eq!(words[1], 0x03020100);
    assert_eq!(decode_state(&words), state);
}

// The owner implements these operations using its exclusive mapped resources.
// No ordinary application mapping, global reset, or security mode change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault { Busy, Timeout, Hardware, StaleCompletion, Quarantined }
pub trait ComboHashOwner {
    fn idle(&mut self) -> Result<bool, Fault>;
    fn clear_local_completion(&mut self) -> Result<(), Fault>;
    fn completed(&mut self) -> Result<bool, Fault>;
    fn load_message(&mut self, words: &[u32;50]) -> Result<(), Fault>;
    // Vendor sequence: count=0, first=false, message/output offsets=0,
    // endian options=0, function=SHA3 (6).
    fn configure_permutation(&mut self) -> Result<(), Fault>;
    fn start(&mut self) -> Result<(), Fault>;
    fn read_output(&mut self) -> Result<[u32;50], Fault>;
    fn quarantine(&mut self);
}
/// Public fixture only. A failed transaction quarantines the owner;
/// recovery must be reviewed separately, never a global reset.
pub fn permute_public(
    owner: &mut impl ComboHashOwner,
    state: &[u8;200],
    mut now_ms: impl FnMut()->u64,
) -> Result<[u8;200], Fault> {
    if !owner.idle()? { return Err(Fault::Busy); }
    let result = (|| {
        owner.clear_local_completion()?;
        if owner.completed()? { return Err(Fault::StaleCompletion); }
        owner.load_message(&encode_state(state))?;
        owner.configure_permutation()?;
        let start = now_ms();
        owner.start()?;
        for _ in 0..100_000 {
            if now_ms().checked_sub(start).ok_or(Fault::Hardware)? >= 100 {
                return Err(Fault::Timeout);
            }
            if owner.completed()? {
                let output = owner.read_output()?;
                owner.clear_local_completion()?;
                return Ok(decode_state(&output));
            }
        }
        Err(Fault::Timeout)
    })();
    if result.is_err() { owner.quarantine(); }
    result
}

// Ethereum domain separation, following the vendor SHA3 sponge structure.
// No software permutation fallback. Bound input to benchmark fixture size.
pub fn keccak_public(
    input: &[u8],
    mut permute: impl FnMut(&[u8;200]) -> Result<[u8;200], Fault>,
) -> Result<[u8;32], Fault> {
    if input.len() > 4096 { return Err(Fault::Hardware); }
    let mut state = [0u8;200];
    let mut blocks = input.chunks_exact(136);
    for block in &mut blocks {
        for (s,b) in state.iter_mut().zip(block) { *s ^= *b; }
        state = permute(&state)?;
    }
    let tail = blocks.remainder();
    for (s,b) in state.iter_mut().zip(tail) { *s ^= *b; }
    state[tail.len()] ^= 0x01;
    state[135] ^= 0x80;
    state = permute(&state)?;
    let mut digest = [0;32];
    digest.copy_from_slice(&state[..32]);
    Ok(digest)
}
#[cfg(test)]
#[test]
fn padding_boundary_and_error_propagation() {
    for len in [0,135,136,137,4096] {
        let data = [0u8;4096];
        let mut calls = 0;
        let result = keccak_public(&data[..len], |state| {
            calls += 1;
            if calls == len/136+1 {
                assert_eq!(state[len%136], if len%136==135 {0x81} else {1});
                assert_eq!(state[135], if len%136==135 {0x81} else {0x80});
            }
            Ok([0;200])
        });
        assert!(result.is_ok());
        assert_eq!(calls,len/136+1);
    }
    assert_eq!(keccak_public(b"abc", |_| Err(Fault::Timeout)), Err(Fault::Timeout));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualificationError { Transport(Fault), ZeroState, Digest(usize) }

/// Requires a real authorized hardware permutation callback on target.
/// Software comparison is a reference only, never a fallback.
pub fn qualify(mut permute: impl FnMut(&[u8;200])->Result<[u8;200],Fault>)
    -> Result<(),QualificationError> {
    let zero = permute(&[0;200]).map_err(QualificationError::Transport)?;
    if !check_zero_output(&zero) { return Err(QualificationError::ZeroState); }
    let data = [0x5a;4096];
    for len in [0,3,135,136,137,256,1024,4096] {
        let input = &data[..len];
        let actual = keccak_public(input, &mut permute).map_err(QualificationError::Transport)?;
        if actual != crate::keccak256(input) { return Err(QualificationError::Digest(len)); }
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn qualification_rejects_zero_output() {
    assert_eq!(qualify(|_| Ok([0;200])), Err(QualificationError::ZeroState));
}
