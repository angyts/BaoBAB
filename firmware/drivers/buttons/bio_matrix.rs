//! Experimental BIO matrix kernel; autonomous raw scans published via FIFO3 only.
//! Host retains debounce and approval policy. No secret data in BIO.
pub const MATRIX_MASK:u32 = 0x12824022;
bao1x_api::bio_code!(matrix_kernel, MATRIX_START, MATRIX_END,
    "li x4, 0x12824022",
    "mv x26, x4",
    "mv x25, x4",
    "mv x23, x0",
    "10:",
    "li x6, 32",
    "li x7, 0",
    "li x8, 2",
    "20:",
    // Break before make: let columns recover with both rows high impedance.
    "li x14, 34",
    "mv x25, x14",
    "li x9, 1000",
    "21:",
    "mv x20, x0",
    "addi x9, x9, -1",
    "bne x9, x0, 21b",
    // Explicitly preload the selected row low before enabling its output.
    "not x14, x6",
    "mv x23, x14",
    "mv x24, x6",
    "li x9, 2000",
    "30:",
    "mv x20, x0",
    "addi x9, x9, -1",
    "bne x9, x0, 30b",
    "mv x10, x21",
    "not x10, x10",
    "li x11, 0",
    "srli x12, x10, 28",
    "andi x12, x12, 1",
    "or x11, x11, x12",
    "srli x12, x10, 24",
    "andi x12, x12, 2",
    "or x11, x11, x12",
    "srli x12, x10, 21",
    "andi x12, x12, 4",
    "or x11, x11, x12",
    "srli x12, x10, 14",
    "andi x12, x12, 8",
    "or x11, x11, x12",
    "srli x12, x10, 10",
    "andi x12, x12, 16",
    "or x11, x11, x12",
    "mv x25, x6",
    "li x13, 2",
    "beq x8, x13, 40f",
    "slli x11, x11, 5",
    "40:",
    "or x7, x7, x11",
    "li x6, 2",
    "addi x8, x8, -1",
    "bne x8, x0, 20b",
    "mv x19, x7",
    "j 10b"
);

use bao1x_api::bio::{BioApi, ClockMode, CoreConfig, Fifo, IoConfig, IoConfigMode, CoreHandle};
use bao1x_api::bio_resources::{BioResources, ResourceSpec, ResourceGrant};
use bao1x_api::{IoSetup, IoxHal, IoxPort, IoxDir, IoxFunction, IoxEnable, IoxDriveStrength};
use bao1x_hal::bio::{Bio, CoreCsr};
use ticktimer::Ticktimer;
use utralib::utra::bio_bdma;
const PINS: [(IoxPort,u8);7] = [(IoxPort::PB,5),(IoxPort::PB,1),(IoxPort::PC,12),(IoxPort::PC,9),(IoxPort::PC,7),(IoxPort::PC,1),(IoxPort::PB,14)];
pub struct BioMatrix {
    bio: Bio, grant: ResourceGrant, rx: CoreCsr,
    rx_handle: Option<CoreHandle>,
    initialized: bool, mapped: bool, fault: bool,
}
impl BioMatrix {
    pub fn new() -> Option<Self> {
        let mut bio = Bio::new();
        log::info!("[BIO-BUTTONS] preclaim availability: {:?}", bio.resource_availability());
        let mut selected = None;
        for core in [bao1x_api::bio::BioCore::Core2, bao1x_api::bio::BioCore::Core3, bao1x_api::bio::BioCore::Core1, bao1x_api::bio::BioCore::Core0] {
            let spec = ResourceSpec::new("BaoBAB buttons").specific_core(core).fifo(Fifo::Fifo3).pins_from_mask(MATRIX_MASK);
            log::info!("[BIO-BUTTONS] checking core={:?} FIFO3 mask={:#x}", core, MATRIX_MASK);
            if let Err(error) = bio.check_resources(&spec) {
                log::warn!("[BIO-BUTTONS] preflight core={:?} rejected: {:?}", core, error);
                continue;
            }
            match bio.claim_resources(&spec) {
                Ok(grant) => { selected = Some(grant); break; }
                Err(error) => log::error!("[BIO-BUTTONS] claim core={:?} rejected: {:?}", core, error),
            }
        }
        let Some(grant) = selected else {
            log::error!("[BIO-BUTTONS] no usable grant; availability={:?}", bio.resource_availability());
            return None;
        };
        #[cfg(feature = "debug-tools")]
        log::info!("[BIO-BUTTONS] grant cores={:?} mask={:#x} FIFO3", grant.cores, MATRIX_MASK);
        log::info!("[BIO-BUTTONS] mapping FIFO handles");
        let Some(rx_handle) = (unsafe { bio.get_core_handle(Fifo::Fifo3) }).ok().flatten() else {
            log::error!("[BIO-BUTTONS] FIFO3 handle mapping failed");
            let _ = bio.release_resources(grant.grant_id); return None;
        };
        let rx = CoreCsr::from_handle(&rx_handle);
        let mut scanner = Self { bio, grant, rx, rx_handle:Some(rx_handle), initialized:false, mapped:false, fault:false };
        if scanner.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL3)!=0 { log::error!("[BIO-BUTTONS] initial FIFO not empty"); scanner.fault=true; return None; }
        let iox = IoxHal::new();
        for (i,(p,n)) in PINS.into_iter().enumerate() {
            iox.setup_pin(p,n,Some(IoxDir::Input),Some(IoxFunction::Gpio),Some(IoxEnable::Enable),Some(if i<2 {IoxEnable::Disable} else {IoxEnable::Enable}),Some(IoxEnable::Disable),Some(IoxDriveStrength::Drive2mA));
        }
        let core = *scanner.grant.cores.first()?;
        log::info!("[BIO-BUTTONS] initializing kernel on {:?}", core);
        scanner.initialized=true;
        match scanner.bio.init_core(core,matrix_kernel(),CoreConfig{clock_mode:ClockMode::TargetFreqInt(1_000_000)}) { Ok(freq) => log::info!("[BIO-BUTTONS] kernel initialized quantum={:?}",freq), Err(e) => { log::error!("[BIO-BUTTONS] kernel init failed: {:?}",e); return None; } }
        scanner.mapped=true;
        if let Err(e) = scanner.bio.setup_io_config(IoConfig{mode:IoConfigMode::SetOnly,mapped:MATRIX_MASK,..IoConfig::default()}) { log::error!("[BIO-BUTTONS] pin mapping failed: {:?}",e); return None; }
        scanner.bio.set_core_run_state(&scanner.grant,true);
        #[cfg(feature = "debug-tools")]
        log::info!("[BIO-BUTTONS] pin mapping and core startup complete; row recovery=1000 settle=2000 quanta");
        Some(scanner)
    }
    pub fn scan(&mut self,timer:&Ticktimer)->Option<u16>{
        if self.fault {return None;}
        self.fault=true;
        let start=timer.elapsed_ms();
        while self.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL3)==0 {
            if timer.elapsed_ms().saturating_sub(start)>100{log::error!("[BIO-BUTTONS] FIFO response timeout");return None;}
            timer.sleep_ms(1).ok()?;
        }
        // FIFO can hold historical samples plus one producer blocked on write.
        // Drain the snapshot and that additional word before consuming a sample.
        let pending = self.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL3).min(8);
        for _ in 0..=pending {
            while self.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL3)==0 {
                if timer.elapsed_ms().saturating_sub(start)>100 { log::error!("[BIO-BUTTONS] drain timeout"); return None; }
                timer.sleep_ms(1).ok()?;
            }
            let _ = self.rx.csr.r(bio_bdma::SFR_RXF3);
        }
        while self.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL3)==0 {
            if timer.elapsed_ms().saturating_sub(start)>100 { log::error!("[BIO-BUTTONS] sample timeout"); return None; }
            timer.sleep_ms(1).ok()?;
        }
        let raw=self.rx.csr.r(bio_bdma::SFR_RXF3);
        if raw>1023{return None;}
        self.fault=false;
        Some(raw as u16)
    }
}
impl Drop for BioMatrix {
    fn drop(&mut self) {
        if self.initialized {
            self.bio.set_core_run_state(&self.grant,false);
            if self.bio.de_init_core(self.grant.cores[0]).is_err(){log::error!("[BIO-BUTTONS] stop failed; grant quarantined");return;}
        }
        if self.mapped && self.bio.setup_io_config(IoConfig{mode:IoConfigMode::ClearOnly,mapped:!MATRIX_MASK,..IoConfig::default()}).is_err(){log::error!("[BIO-BUTTONS] unmap failed; grant quarantined");return;}
        let iox=IoxHal::new();
        for (p,n) in PINS {iox.setup_pin(p,n,Some(IoxDir::Input),Some(IoxFunction::Gpio),Some(IoxEnable::Enable),Some(IoxEnable::Disable),Some(IoxEnable::Disable),None);}
        drop(self.rx_handle.take());
        if !self.fault {let _=self.bio.release_resources(self.grant.grant_id);}
        else {log::error!("[BIO-BUTTONS] FIFO fault; grant quarantined until reboot");}
    }
}
