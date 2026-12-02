//! Streaming BIO I2S transmitter for the MAX98357A.
//!
//! BIO FIFO1 contract: frame_count, then left and right u16 samples per frame.
//! One 32-bit slot per channel: one I2S delay bit, 16 MSB-first sample bits,
//! and 15 zero padding bits. Every bit follows an identical instruction path.
//! DIN=PC8/BIO24, LRCLK=PC10/BIO26, BCLK=PC11/BIO27.
//!
//! Generated from the independently simulated RV32IMC candidate. The compiler
//! reserved BIO-special registers x17, x18, x20, x21, x24, x26 and x31.

use bao1x_api::bio_code;

pub const BIO_DIN: u8 = 24;
pub const BIO_LRCLK: u8 = 26;
pub const BIO_BCLK: u8 = 27;
pub const PIN_MASK: u32 = (1 << BIO_DIN) | (1 << BIO_LRCLK) | (1 << BIO_BCLK);
pub const TARGET_QUANTUM_HZ: u32 = 6_144_000;
pub const MAX_FRAMES: u32 = 120_000;

#[rustfmt::skip]
bio_code!(i2s_audio_kernel, I2S_AUDIO_START, I2S_AUDIO_END,
    "lui sp, 1",
    "call BIO_AUDIO_MAIN",
    "BIO_AUDIO_HALT:",
    "j BIO_AUDIO_HALT",
    "BIO_AUDIO_MAIN:",
    "addi\tsp, sp, -32",
    "sw\ts2, 28(sp)",
    "sw\ts4, 24(sp)",
    "sw\ts5, 20(sp)",
    "sw\ts8, 16(sp)",
    "sw\ts10, 12(sp)",
    "lui\ta0, 53248",
    "mv\ts10, a0",
    "mv\ts8, a0",
    "mv\ta6, a7",
    "lui\ta0, 1048547",
    "addi\ta1, a0, -1217",
    "add\ta1, a1, a6",
    "addi\ta0, a0, -1216",
    "bgeu\ta1, a0, BIO_AUDIO_BB3",
    "lui\ta0, 765184",
    "addi\ta0, a0, 1",
    "mv\ts2, a0",
    "BIO_AUDIO_BB2:",
    "li\ts4, 0",
    "j BIO_AUDIO_BB2",
    "BIO_AUDIO_BB3:",
    "li\tt0, 0",
    "lui\tt3, 32768",
    "lui\ta3, 16384",
    "lui\ta4, 49152",
    "li\tt2, 0",
    "BIO_AUDIO_BB4:",
    "mv\ta0, a7",
    "mv\tt1, a7",
    "slli\ta0, a0, 16",
    "srli\ta0, a0, 1",
    "mv\ts5, t0",
    "li\ta1, 32",
    "BIO_AUDIO_BB5:",
    "srli\ta5, a0, 31",
    "slli\ta0, a0, 1",
    "slli\ta5, a5, 24",
    "mv\ts5, a5",
    "li\ts4, 0",
    "or\ta2, a5, t3",
    "mv\ts5, a2",
    "li\ts4, 0",
    "addi\ta1, a1, -1",
    "mv\ts5, a5",
    "bnez\ta1, BIO_AUDIO_BB5",
    "slli\ta1, t1, 16",
    "srli\ta1, a1, 1",
    "mv\ts5, a3",
    "li\ta0, 32",
    "BIO_AUDIO_BB7:",
    "srli\ta2, a1, 31",
    "slli\ta1, a1, 1",
    "slli\ta2, a2, 24",
    "or\ta5, a2, a3",
    "mv\ts5, a5",
    "li\ts4, 0",
    "or\ta2, a2, a4",
    "mv\ts5, a2",
    "li\ts4, 0",
    "addi\ta0, a0, -1",
    "mv\ts5, a5",
    "bnez\ta0, BIO_AUDIO_BB7",
    "addi\tt2, t2, 1",
    "bne\tt2, a6, BIO_AUDIO_BB4",
    "lui\ta0, 16384",
    "mv\ts5, a0",
    "lui\ta0, 658705",
    "addi\ta0, a0, -1023",
    "mv\ts2, a0",
    "BIO_AUDIO_BB10:",
    "li\ts4, 0",
    "j BIO_AUDIO_BB10"
);
