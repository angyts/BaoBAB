//! Explicit local diagnostics. No arbitrary memory or secret access.
use baobab_welcome::diagnostics::{DiagnosticReport, EvidenceKind, TestId, TestStatus, TEST_INVENTORY};
use ticktimer::Ticktimer;

pub fn run(timer: &Ticktimer, report: &mut DiagnosticReport) {
    for id in TEST_INVENTORY {
        let started = timer.elapsed_ms();
        if matches!(id, TestId::Buttons | TestId::Haptic | TestId::Epaper | TestId::MotionSensor) { continue; }
        report.start_attempt(id).expect("valid diagnostic attempt");
        let result = match id {
            TestId::CpuArithmetic => {
                let a = core::hint::black_box(0x1234u32);
                Some(a.wrapping_mul(3) == 0x369c && a.rotate_left(4) == 0x12340)
            }
            TestId::CpuControlFlow => {
                let mut sum = 0u32;
                for i in 0..core::hint::black_box(16u32) {
                    if i & 1 == 0 { sum += i; }
                }
                Some(sum == 56)
            }
            TestId::CryptoModularArithmeticKat => {
                // Software integer modular arithmetic only; no SCE PKE claim.
                // Keep the hardware diagnostic unavailable until a supported API exists.
                let base = core::hint::black_box(4u64);
                let modulus = core::hint::black_box(497u64);
                let mut value = 1u64;
                for _ in 0..13 { value = (value * base) % modulus; }
                log::info!("[WELCOME-CRYPTO] software modular arithmetic smoke test: {}", value == 445);
                None
            }
            TestId::SchedulerIpc => {
                let before = timer.elapsed_ms();
                Some(timer.sleep_ms(2).is_ok() && timer.elapsed_ms().saturating_sub(before) >= 2)
            }
            TestId::SramScratch | TestId::SramWalkingBits => {
                let mut scratch = std::vec![0u32; 256];
                let mut ok = true;
                for bit in 0..32 {
                    let pattern = 1u32 << bit;
                    for (i, slot) in scratch.iter_mut().enumerate() {
                        *slot = core::hint::black_box(if i & 1 == 0 { pattern } else { !pattern });
                    }
                    for (i, slot) in scratch.iter().enumerate() {
                        ok &= core::hint::black_box(*slot) == if i & 1 == 0 { pattern } else { !pattern };
                    }
                }
                scratch.fill(0);
                Some(ok)
            }
            TestId::I2cDevicePresence => {
                // Existing DRV2605L probe: read-only identity, not motor output.
                let mut haptic = crate::haptic_api::Haptic::new();
                Some(haptic.probe().is_ok())
            }
            TestId::TrngAvailability | TestId::TrngBoundedOutput => {
                // Pinned getrandom Xous scalar protocol: GetTrng=0, count=2.
                // Conditioned service output only; never log returned words.
                let result = xous_names::XousNames::new().and_then(|names| {
                    let cid = names.request_connection_blocking("_TRNG manager_")?;
                    let rounds = if id == TestId::TrngAvailability { 1 } else { 8 };
                    for _ in 0..rounds {
                        match xous::send_message(cid, xous::Message::new_blocking_scalar(0, 2, 0, 0, 0))? {
                            xous::Result::Scalar2(_, _) => {},
                            _ => return Ok(false),
                        }
                    }
                    Ok(true)
                });
                Some(result.unwrap_or(false))
            }
            _ => None,
        };
        let (status, evidence, code) = match result {
            Some(true) => (TestStatus::Pass, EvidenceKind::SoftwareReported, 0),
            Some(false) => (TestStatus::Fail, EvidenceKind::SoftwareReported, 1),
            None => (TestStatus::Unavailable, EvidenceKind::None, 2),
        };
        report.finish(id, status, evidence, timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32, code).expect("valid local outcome");
        log::info!("[WELCOME-REPORT] {:?}: {:?} evidence={:?}", id, status, evidence);
    }
    report.finish_report(timer.elapsed_ms());
}
