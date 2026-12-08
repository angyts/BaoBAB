//! Explicit local diagnostics. No arbitrary memory or secret access.
use baobab_welcome::diagnostics::{DiagnosticReport, EvidenceKind, TestId, TestStatus, TEST_INVENTORY};
use ticktimer::Ticktimer;

pub fn run(timer: &Ticktimer, report: &mut DiagnosticReport) {
    #[cfg(feature = "software-crypto-diagnostics")]
    let software_results = {
        let mut results = [(false, 0u32); 5];
    {
        use sha2::{Digest, Sha256};
        use hmac::{Hmac, Mac};
        use aes::cipher::{BlockEncrypt, BlockDecrypt, KeyInit};
        let started = timer.elapsed_ms();
        let hash = Sha256::digest(b"abc");
        let hash_ok = hash[..] == [0xba,0x78,0x16,0xbf,0x8f,0x01,0xcf,0xea,0x41,0x41,0x40,0xde,0x5d,0xae,0x22,0x23,0xb0,0x03,0x61,0xa3,0x96,0x17,0x7a,0x9c,0xb4,0x10,0xff,0x61,0xf2,0x00,0x15,0xad];
        software_results[0] = (hash_ok, timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32);
        log::info!("[WELCOME-CRYPTO] SHA256 backend=CPU/sha2 elapsed_ms={} pass={}", timer.elapsed_ms().saturating_sub(started), hash_ok);
        let started = timer.elapsed_ms();
        let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(&[0x0b;20]).expect("public HMAC vector");
        mac.update(b"Hi There");
        let hmac_ok = mac.verify_slice(&[0xb0,0x34,0x4c,0x61,0xd8,0xdb,0x38,0x53,0x5c,0xa8,0xaf,0xce,0xaf,0x0b,0xf1,0x2b,0x88,0x1d,0xc2,0x00,0xc9,0x83,0x3d,0xa7,0x26,0xe9,0x37,0x6c,0x2e,0x32,0xcf,0xf7]).is_ok();
        software_results[1] = (hmac_ok, timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32);
        log::info!("[WELCOME-CRYPTO] HMAC-SHA256 backend=CPU/hmac elapsed_ms={} pass={}", timer.elapsed_ms().saturating_sub(started), hmac_ok);
        let started = timer.elapsed_ms();
        let cipher = aes::Aes256::new_from_slice(&[0;32]).expect("public AES vector");
        let mut block = aes::cipher::Block::<aes::Aes256>::default();
        cipher.encrypt_block(&mut block);
        let encrypted_ok = block[..] == [0xdc,0x95,0xc0,0x78,0xa2,0x40,0x89,0x89,0xad,0x48,0xa2,0x14,0x92,0x84,0x20,0x87];
        cipher.decrypt_block(&mut block);
        software_results[2] = (encrypted_ok && block[..] == [0;16], timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32);
        log::info!("[WELCOME-CRYPTO] AES256 backend=CPU/aes elapsed_ms={} pass={}", timer.elapsed_ms().saturating_sub(started), encrypted_ok && block[..] == [0;16]);
        use sha3::Keccak256;
        use k256::ecdsa::{SigningKey, VerifyingKey};
        let started = timer.elapsed_ms();
        let digest = Keccak256::digest(b"");
        let keccak_ok = digest[..] == [0xc5,0xd2,0x46,0x01,0x86,0xf7,0x23,0x3c,0x92,0x7e,0x7d,0xb2,0xdc,0xc7,0x03,0xc0,0xe5,0x00,0xb6,0x53,0xca,0x82,0x27,0x3b,0x7b,0xfa,0xd8,0x04,0x5d,0x85,0xa4,0x70];
        software_results[3] = (keccak_ok, timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32);
        log::info!("[WELCOME-CRYPTO] Keccak256 backend=CPU/sha3 elapsed_ms={} pass={}", timer.elapsed_ms().saturating_sub(started), keccak_ok);
        // Public fixture scalar 1; never use for real funds.
        let mut fixture = [0u8;32]; fixture[31] = 1;
        let started = timer.elapsed_ms();
        let key = SigningKey::from_slice(&fixture).expect("public fixture");
        let (sig, recid) = key.sign_prehash_recoverable(&digest).expect("public digest");
        log::info!("[WELCOME-CRYPTO] ECDSA-secp256k1 sign backend=CPU/k256 elapsed_ms={}", timer.elapsed_ms().saturating_sub(started));
        let started = timer.elapsed_ms();
        let recovered = VerifyingKey::recover_from_prehash(&digest, &sig, recid);
        let point = key.verifying_key().to_encoded_point(false);
        let address = Keccak256::digest(&point.as_bytes()[1..]);
        let address_ok = address[12..] == [0x7e,0x5f,0x45,0x52,0x09,0x1a,0x69,0x12,0x5d,0x5d,0xfc,0xb7,0xb8,0xc2,0x65,0x90,0x29,0x39,0x5b,0xdf];
        let recovery_ok = recovered.as_ref().map_or(false, |v| v == key.verifying_key());
        software_results[4] = (recovery_ok && address_ok && keccak_ok, timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32);
        log::info!("[WELCOME-CRYPTO] ECDSA-secp256k1 recovery+address backend=CPU/k256+sha3 elapsed_ms={} pass={}", timer.elapsed_ms().saturating_sub(started), recovery_ok && address_ok && keccak_ok);
    }

        results
    };
    #[cfg(not(feature = "software-crypto-diagnostics"))]
    let software_results = [(false, 0u32); 5];
    for id in TEST_INVENTORY {
        let started = timer.elapsed_ms();
        if matches!(id, TestId::Buttons | TestId::Haptic | TestId::Epaper | TestId::MotionSensor | TestId::UsbRoundTrip | TestId::ClientAudio) { continue; }
        report.start_attempt(id).expect("valid diagnostic attempt");
        if (48..=52).contains(&(id as u8)) {
            #[cfg(feature = "software-crypto-diagnostics")]
            {
                let (ok, duration) = software_results[(id as u8 - 48) as usize];
                report.finish(id, if ok { TestStatus::Pass } else { TestStatus::Fail }, EvidenceKind::SoftwareReported, duration, if ok { 0 } else { 1 }).expect("software diagnostic outcome");
            }
            #[cfg(not(feature = "software-crypto-diagnostics"))]
            {
                report.finish(id, TestStatus::Unavailable, EvidenceKind::None, 0, 2).expect("software diagnostic unavailable");
            }
            continue;
        }
        let result = match id {
            TestId::CpuArithmetic => Some(baobab_welcome::silicon_smoke::arithmetic()),
            TestId::CpuControlFlow => Some(baobab_welcome::silicon_smoke::control_flow()),
            TestId::CryptoModularArithmeticKat => {
                // Software integer modular arithmetic only; no SCE PKE claim.
                // Keep the hardware diagnostic unavailable until a supported API exists.
                let base = core::hint::black_box(4u64);
                let modulus = core::hint::black_box(497u64);
                let mut value = 1u64;
                for _ in 0..13 { value = (value * base) % modulus; }
                log::info!("[WELCOME-CRYPTO] software modular arithmetic backend=CPU elapsed_ms={} pass={}", timer.elapsed_ms().saturating_sub(started), value == 445);
                None
            }
            TestId::RramReadOnly => {
                log::info!("[WELCOME-RRAM] live readback unavailable: pinned Reram::new changes controller configuration and claims IRQ; no approved read-only region adapter");
                log::info!("[WELCOME-RRAM] host candidate-SHA256SUMS.txt provides build artifact evidence only");
                None
            }
            TestId::SecurityStatusReadOnly => {
                log::info!("[WELCOME-SECURITY] live security status unavailable; development firmware is not production attestation");
                None
            }
            TestId::FirmwareIdentity => {
                let version = timer.get_version();
                log::info!("[WELCOME-IDENTITY] Xous={} Welcome={} source=local-version-API; not attestation", version, env!("CARGO_PKG_VERSION"));
                Some(!version.to_string().trim().is_empty())
            }
            TestId::BioCore0 | TestId::BioCore1 | TestId::BioCore2 | TestId::BioCore3 => {
                let core = bao1x_api::bio::BioCore::from((id as u8 - TestId::BioCore0 as u8) as usize);
                let result = crate::bio_diagnostic::round_trip(core, timer, false);
                log::info!("[WELCOME-BIO] core={:?} backend=BIO FIFO1->FIFO2 result={:?}", core, result);
                result
            }
            TestId::BioFifo0 | TestId::BioFifo1 | TestId::BioFifo2 | TestId::BioFifo3 => {
                let outer = matches!(id, TestId::BioFifo0 | TestId::BioFifo3);
                let mut result = None;
                for index in 0..4usize {
                    result = crate::bio_diagnostic::round_trip(bao1x_api::bio::BioCore::from(index), timer, outer);
                    if result.is_some() { break; }
                }
                log::info!("[WELCOME-BIO] {:?} backend=BIO pair={} result={:?}", id, if outer { "FIFO0->FIFO3" } else { "FIFO1->FIFO2" }, result);
                result
            }
            TestId::BioResourceRelease => {
                use bao1x_api::bio_resources::{BioResources, ResourceSpec};
                use bao1x_api::bio::BioCore;
                let bio = bao1x_hal::bio::Bio::new();
                let mut checked = 0;
                let mut ok = true;
                for index in 0..4usize {
                    let spec = ResourceSpec::new("BaoBAB Welcome resource diagnostic").specific_core(BioCore::from(index));
                    if let Ok(grant) = bio.claim_resources(&spec) {
                        checked += 1;
                        let released = bio.release_resources(grant.grant_id).is_ok();
                        ok &= released;
                        if !released { break; }
                        match bio.claim_resources(&spec) {
                            Ok(second) => { if bio.release_resources(second.grant_id).is_err() { ok = false; break; } }
                            Err(_) => { checked -= 1; }
                        }
                    }
                }
                log::info!("[WELCOME-BIO] backend=HAL resource manager core grants checked={} release_ok={}; no core execution tested", checked, ok);
                if !ok { Some(false) } else if checked == 4 { Some(true) } else { None }
            }
            TestId::Rtc => {
                // Pinned Xous libstd wall-clock service is backed by PL031.
                // Read only; never set time or alarms.
                let mono_before = timer.elapsed_ms();
                let before = std::time::SystemTime::now();
                let slept = timer.sleep_ms(1100).is_ok();
                let delta = std::time::SystemTime::now().duration_since(before);
                let mono_delta = timer.elapsed_ms().saturating_sub(mono_before);
                let ok = slept && mono_delta >= 1100 && delta.as_ref().map_or(false, |d| d.as_millis() >= 900 && d.as_millis() <= 3000 && d.as_millis().abs_diff(mono_delta as u128) <= 1100);
                log::info!("[WELCOME-RTC] monotonic_delta_ms={}", mono_delta);
                log::info!("[WELCOME-RTC] backend=Xous/PL031 wall-clock delta_ms={:?}; epoch accuracy not tested", delta.map(|d| d.as_millis()));
                Some(ok)
            }
            TestId::SchedulerIpc => {
                let before = timer.elapsed_ms();
                Some(timer.sleep_ms(2).is_ok() && timer.elapsed_ms().saturating_sub(before) >= 2)
            }
            TestId::SramScratch | TestId::SramWalkingBits => {
                let mut scratch = Box::new([0u32; baobab_welcome::silicon_smoke::WORDS]);
                let walking = id == TestId::SramWalkingBits;
                let ok = baobab_welcome::silicon_smoke::memory_patterns(&mut scratch, walking);
                log::info!("[WELCOME-SRAM] allocated_bytes=1024 rounds={} pass={}; not full physical SRAM coverage", if walking { 64 } else { 6 }, ok);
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
            TestId::Audio => { log::info!("[WELCOME-AUDIO] browser fallback available; native speaker unqualified"); None }
            TestId::PeripheralUdma | TestId::BioBdma | TestId::SceDma => { log::info!("[WELCOME-DMA] {:?}: no qualified isolated transfer adapter in Welcome", id); None }
            _ => None,
        };
        let (status, evidence, code) = match result {
            Some(true) => (TestStatus::Pass, EvidenceKind::SoftwareReported, 0),
            Some(false) => (TestStatus::Fail, EvidenceKind::SoftwareReported, 1),
            None => (TestStatus::Unavailable, EvidenceKind::None, 2),
        };
        report.finish(id, status, evidence, timer.elapsed_ms().saturating_sub(started).min(u32::MAX as u64) as u32, code).expect("valid local outcome");
        log::info!("[WELCOME-REPORT] {:?}: {:?} evidence={:?} elapsed_ms={}", id, status, evidence, timer.elapsed_ms().saturating_sub(started));
    }
    report.finish_report(timer.elapsed_ms());
}
