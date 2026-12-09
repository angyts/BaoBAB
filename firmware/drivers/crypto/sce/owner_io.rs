//! Experimental HAL-side adapter. Do not include in ordinary applications.
//! Register offsets from pinned Xous utralib; transfer layout from Daric hash.c.
use core::{ptr::NonNull, marker::PhantomData};
use crate::sce_keccak::Fault;
use crate::sce_registers::OwnerIo;

pub struct MappedIo<'a> {
    regs: NonNull<u32>,
    ram: NonNull<u32>,
    _exclusive: PhantomData<&'a mut ()>,
}
impl<'a> MappedIo<'a> {
    /// # Safety
    /// Caller is the trusted HAL owner and must hold exclusive access to
    /// the ComboHash register page and shared SCE RAM page for this lifetime.
    /// Both pointers must be aligned, valid device mappings of at least 4096
    /// bytes. RAM points to the page containing MSG at +0x400 and HOUT at +0x600.
    /// No other engine may use overlapping RAM during this transaction.
    pub unsafe fn from_owned_pages(regs: *mut u32, ram: *mut u32) -> Self {
        Self {
            regs: NonNull::new(regs).expect("register mapping"),
            ram: NonNull::new(ram).expect("RAM mapping"),
            _exclusive: PhantomData,
        }
    }
}
impl OwnerIo for MappedIo<'_> {
    fn read_reg(&mut self, word: usize) -> Result<u32,Fault> {
        if !matches!(word, 2 | 3) { return Err(Fault::Hardware); }
        Ok(unsafe { self.regs.as_ptr().add(word).read_volatile() })
    }
    fn write_reg(&mut self, word: usize, value: u32) -> Result<(),Fault> {
        let allowed = match word {
            0 => value == 6,
            1 => value == 0x5a,
            3 => value == 0x0f,
            4 => value <= 0x3f, // OPT1 (hash count)
            5 => value <= 0x3f, // OPT2 fields
            6 => value <= 0xff, // OPT3
            7 => value <= 0xff, // BLKT0
            12 | 13 | 15 => value == 0, // fixed segment-relative MSG/HOUT/HOUT2 offsets
            _ => false,
        };
        if !allowed { return Err(Fault::Hardware); }
        unsafe { self.regs.as_ptr().add(word).write_volatile(value); }
        Ok(())
    }
    fn write_message(&mut self, words: &[u32;50]) -> Result<(),Fault> {
        for (i, word) in words.iter().enumerate() {
            unsafe { self.ram.as_ptr().add(0x400/4+i).write_volatile(*word); }
        }
        Ok(())
    }
    fn read_hash_output(&mut self) -> Result<[u32;50],Fault> {
        Ok(core::array::from_fn(|i| unsafe {
            self.ram.as_ptr().add(0x600/4+i).read_volatile()
        }))
    }
}
