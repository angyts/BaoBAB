//! Minimal internal BIO test: no GPIO or DMA configuration.
use bao1x_api::bio::{BioApi, BioCore, ClockMode, CoreConfig, Fifo};
use bao1x_api::bio_resources::{BioResources, ResourceSpec};
use bao1x_hal::bio::{Bio, CoreCsr};
use ticktimer::Ticktimer;
use utralib::utra::bio_bdma;

bao1x_api::bio_code!(diagnostic_kernel, DIAG_START, DIAG_END,
    "10:",
    "mv x5, x17",
    "addi x5, x5, 7",
    "mv x18, x5",
    "j 10b"
);

/// None means unavailable resources; false means attempted but failed.
bao1x_api::bio_code!(diagnostic_outer_kernel, DIAG_OUTER_START, DIAG_OUTER_END,
    "10:",
    "mv x5, x16",
    "addi x5, x5, 7",
    "mv x19, x5",
    "j 10b"
);

pub fn round_trip(core: BioCore, timer: &Ticktimer, outer: bool) -> Option<bool> {
    let (tx_fifo, rx_fifo, tx_level, rx_level, tx_reg, rx_reg) = if outer {
        (Fifo::Fifo0, Fifo::Fifo3, bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL0, bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL3, bio_bdma::SFR_TXF0, bio_bdma::SFR_RXF3)
    } else {
        (Fifo::Fifo1, Fifo::Fifo2, bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL1, bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL2, bio_bdma::SFR_TXF1, bio_bdma::SFR_RXF2)
    };
    let mut bio = Bio::new();
    let spec = ResourceSpec::new("BaoBAB internal BIO diagnostic")
        .specific_core(core).fifo(tx_fifo).fifo(rx_fifo);
    let grant = bio.claim_resources(&spec).ok()?;
    let result = (|| {
        let tx_handle = unsafe { bio.get_core_handle(tx_fifo) }.ok().flatten()?;
        let rx_handle = unsafe { bio.get_core_handle(rx_fifo) }.ok().flatten()?;
        let mut tx = CoreCsr::from_handle(&tx_handle);
        let rx = CoreCsr::from_handle(&rx_handle);
        if tx.csr.rf(tx_level) != 0 ||
            rx.csr.rf(rx_level) != 0 { return None; }
        if bio.init_core(core, if outer { diagnostic_outer_kernel() } else { diagnostic_kernel() }, CoreConfig { clock_mode: ClockMode::TargetFreqInt(1_000_000) }).is_err() { return Some(false); }
        bio.set_core_run_state(&grant, true);
        let mut ok = true;
        for word in [0u32, 35, 0xffff_fffc] {
            tx.csr.wo(tx_reg, word);
            let start = timer.elapsed_ms();
            while rx.csr.rf(rx_level) == 0 {
                if timer.elapsed_ms().saturating_sub(start) >= 100 { ok = false; break; }
                let _ = timer.sleep_ms(1);
            }
            if !ok { break; }
            if rx.csr.r(rx_reg) != word.wrapping_add(7) { ok = false; break; }
        }
        bio.set_core_run_state(&grant, false);
        let stopped = bio.de_init_core(core).is_ok();
        Some(ok && stopped)
    })();
    // A failed test may leave a queued word or a core in an uncertain state.
    // Quarantine the grant until reboot rather than handing it to another driver.
    if result == Some(false) {
        log::error!("[WELCOME-BIO] failed diagnostic; resource grant quarantined until reboot");
        return Some(false);
    }
    let released = bio.release_resources(grant.grant_id).is_ok();
    if !released { Some(false) } else { result }
}
