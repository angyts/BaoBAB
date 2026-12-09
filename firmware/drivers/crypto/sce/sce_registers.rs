//! Register sequence adapted from CrossBar Daric SDK hash.c and pinned Xous
//! sha2-bao1x/src/sha256.rs. No mapping or global SCE configuration here.
use crate::sce_keccak::{ComboHashOwner, Fault};

/// Implement only inside the trusted SCE owner, with exclusive shared RAM access.
pub trait OwnerIo {
    fn read_reg(&mut self, word: usize) -> Result<u32, Fault>;
    fn write_reg(&mut self, word: usize, value: u32) -> Result<(), Fault>;
    fn write_message(&mut self, words: &[u32;50]) -> Result<(), Fault>;
    fn read_hash_output(&mut self) -> Result<[u32;50], Fault>;
}
pub struct ComboHash<I> { io: I, quarantined: bool }
impl<I: OwnerIo> ComboHash<I> {
    pub fn new(io: I) -> Self { Self { io, quarantined: false } }
}
impl<I: OwnerIo> ComboHashOwner for ComboHash<I> {
    fn idle(&mut self) -> Result<bool, Fault> {
        if self.quarantined { return Err(Fault::Quarantined); }
        Ok(self.io.read_reg(2)? & 0xff == 0)
    }
    fn clear_local_completion(&mut self) -> Result<(), Fault> {
        self.io.write_reg(3, 0x0f)
    }
    fn completed(&mut self) -> Result<bool, Fault> {
        let flags = self.io.read_reg(3)?;
        if flags & 0x40 != 0 { return Err(Fault::Hardware); }
        Ok(flags & 1 != 0 && self.io.read_reg(2)? & 0xff == 0)
    }
    fn load_message(&mut self, words: &[u32;50]) -> Result<(), Fault> {
        self.io.write_message(words)
    }
    fn configure_permutation(&mut self) -> Result<(), Fault> {
        // ComboHash offsets from bao1x_peri.svd.
        // Segment pointer fields are segment IDs/offsets, not raw MMIO addresses.
        self.io.write_reg(0x30 / 4, 0)?;
        self.io.write_reg(0x34 / 4, 0)?;
        self.io.write_reg(0x3c / 4, 0)?;
        self.io.write_reg(0x10 / 4, 0)?;
        self.io.write_reg(0x14 / 4, 0)?;
        self.io.write_reg(0x18 / 4, 0)?;
        self.io.write_reg(0x1c / 4, 0x40)?;
        self.io.write_reg(0x00 / 4, 6)
    }
    fn start(&mut self) -> Result<(), Fault> { self.io.write_reg(1,0x5a) }
    fn read_output(&mut self) -> Result<[u32;50], Fault> { self.io.read_hash_output() }
    fn quarantine(&mut self) { self.quarantined = true; }
}
