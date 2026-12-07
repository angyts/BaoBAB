//! Bounded CPU and allocated-memory smoke tests; no physical address access.
use core::hint::black_box;

pub fn arithmetic() -> bool {
    let a = black_box(0x1234_5678u32);
    let b = black_box(0x0101_0101u32);
    let n = black_box(-12345i32);
    let wide = black_box(0x1_0000_0001u64);
    a.wrapping_add(b) == 0x1335_5779
        && a.wrapping_sub(b) == 0x1133_5577
        && a.wrapping_mul(3) == 0x369d_0368
        && a.rotate_left(8) == 0x3456_7812
        && (a >> 16) == 0x1234
        && (a & b) == 0
        && (a | b) == 0x1335_5779
        && (a ^ b) == 0x1335_5779
        && black_box(u32::MAX).wrapping_add(1) == 0
        && n / 17 == -726 && n % 17 == -3
        && black_box(12345u32) / 17 == 726
        && wide.wrapping_mul(3) == 0x3_0000_0003
        && wide / 2 == 0x8000_0000
}

pub fn control_flow() -> bool {
    let mut sum = 0u32;
    for i in 0..black_box(16u32) {
        for j in 0..black_box(4u32) {
            if (i + j) & 1 == 0 { sum += i * 4 + j; }
        }
    }
    sum == 1008
}

pub const WORDS: usize = 256;
pub fn memory_patterns(scratch: &mut [u32; WORDS], walking: bool) -> bool {
    let rounds = if walking { 64 } else { 6 };
    let pattern = |round: usize, i: usize| -> u32 {
        if walking {
            let bit = 1u32 << (round % 32);
            if round < 32 { bit } else { !bit }
        } else {
            match round {
                0 => 0,
                1 => u32::MAX,
                2 => if i & 1 == 0 { 0xaaaa_aaaa } else { 0x5555_5555 },
                3 => if i & 1 == 0 { 0x5555_5555 } else { 0xaaaa_aaaa },
                4 => (i as u32).wrapping_mul(0x9e37_79b9),
                _ => !(i as u32).wrapping_mul(0x9e37_79b9),
            }
        }
    };
    let mut ok = true;
    for round in 0..rounds {
        for (i, slot) in scratch.iter_mut().enumerate() {
            *slot = black_box(pattern(round, i));
        }
        black_box(&mut *scratch);
        for (i, slot) in scratch.iter().enumerate() {
            ok &= black_box(*slot) == pattern(round, i);
        }
    }
    scratch.fill(0);
    black_box(&mut *scratch);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cpu_vectors() { assert!(arithmetic()); assert!(control_flow()); }
    #[test] fn both_memory_modes() {
        let mut scratch = [0u32; WORDS];
        assert!(memory_patterns(&mut scratch, false));
        assert!(memory_patterns(&mut scratch, true));
        assert_eq!(scratch, [0; WORDS]);
    }
}
