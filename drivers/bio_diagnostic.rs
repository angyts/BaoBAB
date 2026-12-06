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
pub fn round_trip(core: BioCore, timer: &Ticktimer) -> Option<bool> {
    let mut bio = Bio::new();
    let spec = ResourceSpec::new("BaoBAB internal BIO diagnostic")
        .specific_core(core).fifo(Fifo::Fifo1).fifo(Fifo::Fifo2);
    let grant = bio.claim_resources(&spec).ok()?;
    let result = (|| {
        let tx_handle = unsafe { bio.get_core_handle(Fifo::Fifo1) }.ok().flatten()?;
        let rx_handle = unsafe { bio.get_core_handle(Fifo::Fifo2) }.ok().flatten()?;
        let mut tx = CoreCsr::from_handle(&tx_handle);
        let rx = CoreCsr::from_handle(&rx_handle);
        if tx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL1) != 0 ||
            rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL2) != 0 { return None; }
        if bio.init_core(core, diagnostic_kernel(), CoreConfig { clock_mode: ClockMode::TargetFreqInt(1_000_000) }).is_err() { return Some(false); }
        bio.set_core_run_state(&grant, true);
        let mut ok = true;
        for word in [0u32, 35, 0xffff_fffc] {
            tx.csr.wo(bio_bdma::SFR_TXF1, word);
            let start = timer.elapsed_ms();
            while rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL2) == 0 {
                if timer.elapsed_ms().saturating_sub(start) >= 100 { ok = false; break; }
                let _ = timer.sleep_ms(1);
            }
            if !ok { break; }
            if rx.csr.r(bio_bdma::SFR_RXF2) != word.wrapping_add(7) { ok = false; break; }
        }
        bio.set_core_run_state(&grant, false);
        Some(ok && bio.de_init_core(core).is_ok())
    })();
    let released = bio.release_resources(grant.grant_id).is_ok();
    if !released { Some(false) } else { result }
}
