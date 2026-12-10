//! Xous/Dabao BIO-backed SoftSPI adapter for the blue V1.5 e-paper wiring.
//!
//! BIO owns the high-rate PC0/PC2/PC3 signals. PB2/DC, PB3/RESET and PB4/BUSY
//! use the existing HAL IOX IPC API. No per-edge GPIO IPC is used.
//!
//! The BIO mapping is based on the pinned Xous source and BaoBAB wiring plan:
//! BIO16=PC0/SCK, BIO18=PC2/bidirectional DIN, BIO19=PC3/CS1.
//!
//! This is an MVP transport, not yet the long-term HAL-resident pin-lease
//! service. The BIO resource manager claims the three PC pins. The current
//! Xous revision has no general IOX lease for the PB control pins; therefore
//! run this on the minimal Dabao image with no competing owner of PB2/PB3/PB4.

use bao1x_api::bio::{
    BioApi, ClockMode, CoreConfig, Fifo, IoConfig, IoConfigMode,
};
use bao1x_api::bio_resources::{BioResources, ResourceGrant, ResourceSpec};
use bao1x_api::{
    IoxDir, IoxDriveStrength, IoxEnable, IoxFunction, IoxHal, IoxPort, IoxValue, IoSetup,
};
use bao1x_hal::bio::{Bio, CoreCsr};
use baobab_system_core::epaper::{TransportError, MIN_NORMAL_REFRESH_INTERVAL_MS};
use baobab_system_core::softspi::SoftSpiIo;
use ticktimer::Ticktimer;
use utralib::utra::bio_bdma;

const BIO_SCK: u8 = 16;
const BIO_DATA: u8 = 18;
const BIO_CS: u8 = 19;
const BIO_PIN_MASK: u32 = (1 << BIO_SCK) | (1 << BIO_DATA) | (1 << BIO_CS);
const CLOCK_MASK: u32 = 1 << BIO_SCK;
const DATA_MASK: u32 = 1 << BIO_DATA;
const CS_MASK: u32 = 1 << BIO_CS;
const SPI_QUANTUM_HZ: u32 = 1_000_000; // two quanta per bit => 500kHz, matching MicroPython SoftSPI
const FIFO_TIMEOUT_MS: u64 = 2_000;
const _: () = assert!(BIO_PIN_MASK == ((1 << 16) | (1 << 18) | (1 << 19)));
const _: () = assert!(SPI_QUANTUM_HZ / 2 == 500_000);
const CONTROL_FLUSH: u32 = 2;
const BIO_UNMAP_MASK: u32 = !BIO_PIN_MASK;

bao1x_api::bio_code!(epaper_spi_kernel, EPAPER_SPI_START, EPAPER_SPI_END,
    // The host sends four initial FIFO1 words: all-pin mask, SCK mask,
    // bidirectional data mask, and CS mask.
    "mv x4, x17",
    "mv x5, x17",
    "mv x6, x17",
    "mv x7, x17",
    "mv x26, x4",       // constrain all BIO GPIO operations to claimed pins
    "mv x24, x4",       // configure SCK, DATA and CS as outputs
    "xori x10, x5, -1",
    "mv x23, x10",       // SCK idle low
    "xori x10, x6, -1",
    "mv x23, x10",       // DATA idle low
    "mv x22, x7",       // CS idle high
    "10:",              // transaction command loop
    "mv x8, x17",       // fetch next host word
    "srli x12, x8, 8",  // nonzero high byte means data byte
    "bne x12, x0, 30f",
    "beq x8, x0, 20f",  // control 0: assert CS
    "addi x13, x0, 2",
    "beq x8, x13, 25f", // control 2: drain queued bytes, keep CS asserted
    // control 1: release CS and return a completion token
    "mv x22, x7",
    "addi x13, x0, 0xa5",
    "mv x18, x13",
    "j 10b",
    "25:",
    "addi x13, x0, 0xa5",
    "mv x18, x13",      // transfer-complete token; CS remains low
    "j 10b",
    "20:",
    "xori x10, x7, -1",
    "mv x23, x10",       // CS low
    "mv x20, x0",       // CS setup quantum
    "j 10b",
    "30:",
    "andi x9, x8, 255", // data byte
    "addi x14, x0, 128",// MSB mask
    "addi x15, x0, 8",  // eight bits per byte
    "40:",
    "and x13, x9, x14",
    "beq x13, x0, 50f",
    "mv x22, x6",       // DATA high
    "j 60f",
    "50:",
    "xori x10, x6, -1",
    "mv x23, x10",       // DATA low
    "60:",
    "mv x20, x0",       // data setup; SCK is low
    "mv x22, x5",       // rising edge: panel samples DATA
    "mv x20, x0",       // high phase
    "xori x10, x5, -1",
    "mv x23, x10",       // falling edge
    "srli x14, x14, 1",
    "addi x15, x15, -1",
    "bne x15, x0, 40b",
    "j 10b"
);

pub struct BioSpiIo {
    bio: Bio,
    grant: ResourceGrant,
    core: bao1x_api::bio::BioCore,
    // Keep the FIFO mappings alive for the lifetime of the CSR wrappers.
    _tx_handle: Option<bao1x_api::bio::CoreHandle>,
    _rx_handle: Option<bao1x_api::bio::CoreHandle>,
    tx: CoreCsr,
    rx: CoreCsr,
    iox: IoxHal,
    ticktimer: Ticktimer,
    current_dc_data: bool,
    busy_wait_sequence: u32,
    bio_completion_sequence: u32,
    last_normal_refresh_completed_ms: Option<u64>,
    core_initialized: bool,
    core_running: bool,
    pins_mapped: bool,
    gpio_mode: bool,
    transaction_started_ms: Option<u64>,
}

fn unmap_our_bio_pins() -> IoConfig {
    // ClearOnly computes !config & current for inversion/bypass registers.
    // Zero-valued defaults therefore preserve those shared global settings.
    // The pin mapping mask is inverted by IOX itself, so use !BIO_PIN_MASK to
    // clear only PC0/PC2/PC3 and leave every other BIO mapping untouched.
    IoConfig {
        mode: IoConfigMode::ClearOnly,
        mapped: BIO_UNMAP_MASK,
        sync_bypass: DATA_MASK | CS_MASK,
        ..IoConfig::default()
    }
}

impl BioSpiIo {
    pub fn new(ticktimer: Ticktimer) -> Result<Self, TransportError> {
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 00] connecting to Xous BIO resource service");
        let mut bio = Bio::new();
        let iox = IoxHal::new();
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 01] BIO and IOX clients connected");

        // Claim an arbitrary free BIO core, the two required FIFOs, and only
        // the three PC pins used by this display. Never assume Core0/FIFO0.
        let spec = ResourceSpec::new("BaoBaB-ePaper")
            .any_core()
            .fifo(Fifo::Fifo1)
            .fifo(Fifo::Fifo2)
            .pins_from_mask(BIO_PIN_MASK);
        let grant = match bio.claim_resources(&spec) {
            Ok(grant) => grant,
            Err(error) => {
                #[cfg(feature = "debug-boot")]
                log::error!("[WELCOME-BOOT BIO FAIL] resource claim rejected: {:?}", error);
                return Err(TransportError::Io);
            }
        };
        let core = match grant.cores.first() {
            Some(core) => *core,
            None => {
                #[cfg(feature = "debug-boot")]
                log::error!("[WELCOME-BOOT BIO FAIL] resource grant contained no BIO core");
                let _ = bio.release_resources(grant.grant_id);
                return Err(TransportError::Io);
            }
        };
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 02] granted core {:?}, FIFO1/FIFO2 and BIO mask {:#010x}", core, BIO_PIN_MASK);

        // The controller control pins stay on IOX. PB2/DC and PB3/RESET are
        // outputs; PB4/BUSY is active-high input.
        iox.setup_pin(
            IoxPort::PB,
            2,
            Some(IoxDir::Output),
            Some(IoxFunction::Gpio),
            Some(IoxEnable::Disable),
            Some(IoxEnable::Disable),
            None,
            Some(IoxDriveStrength::Drive2mA),
        );
        iox.setup_pin(
            IoxPort::PB,
            3,
            Some(IoxDir::Output),
            Some(IoxFunction::Gpio),
            Some(IoxEnable::Disable),
            Some(IoxEnable::Disable),
            None,
            Some(IoxDriveStrength::Drive2mA),
        );
        iox.setup_pin(
            IoxPort::PB,
            4,
            Some(IoxDir::Input),
            Some(IoxFunction::Gpio),
            Some(IoxEnable::Enable),
            Some(IoxEnable::Disable),
            None,
            None,
        );
        // Match the recorded MicroPython pin startup levels exactly:
        // DC low, RESET high. The BIO bootstrap holds SCK/DIN low and CS high.
        iox.set_gpio_pin_value(IoxPort::PB, 2, IoxValue::Low);
        iox.set_gpio_pin_value(IoxPort::PB, 3, IoxValue::High);
        // Preload PC0/PC2/PC3 GPIO latches before the BIO mux is enabled.
        for pin in [0, 2, 3] {
            iox.setup_pin(IoxPort::PC, pin, Some(IoxDir::Input), Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable), Some(IoxEnable::Disable), None,
                Some(IoxDriveStrength::Drive2mA));
            iox.set_gpio_pin_value(IoxPort::PC, pin,
                if pin == 3 { IoxValue::High } else { IoxValue::Low });
            iox.setup_pin(IoxPort::PC, pin, Some(IoxDir::Output), None, None, None, None, None);
        }
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 03] PB2/DC, PB3/RESET, PB4/BUSY configured");

        match bio.init_core(
            core,
            epaper_spi_kernel(),
            CoreConfig { clock_mode: ClockMode::TargetFreqInt(SPI_QUANTUM_HZ) },
        ) {
            Ok(actual_quantum_hz) => {
                log::info!("[WELCOME-BIO-SPI] requested BIO quantum={}Hz actual={:?}Hz; target SCK~{}kHz",
                    SPI_QUANTUM_HZ, actual_quantum_hz, SPI_QUANTUM_HZ / 2_000);
            }
            Err(error) => {
                #[cfg(feature = "debug-boot")]
                log::error!("[WELCOME-BOOT BIO FAIL] BIO core initialisation failed: {:?}", error);
                let _ = bio.release_resources(grant.grant_id);
                return Err(TransportError::Io);
            }
        }

        if let Err(error) = bio.setup_io_config(IoConfig {
            mode: IoConfigMode::SetOnly,
            mapped: BIO_PIN_MASK,
            snap_outputs: None,
            sync_bypass: DATA_MASK | CS_MASK,
            ..IoConfig::default()
        }) {
            #[cfg(feature = "debug-boot")]
            log::error!("[WELCOME-BOOT BIO FAIL] BIO pin mapping failed: {:?}", error);
            let _ = bio.de_init_core(core);
            let _ = bio.setup_io_config(unmap_our_bio_pins());
            let _ = bio.release_resources(grant.grant_id);
            return Err(TransportError::Io);
        }

        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 05] BIO pins mapped; starting BIO core");
        bio.set_core_run_state(&grant, true);
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 06] BIO core running");

        let tx_handle = match unsafe { bio.get_core_handle(Fifo::Fifo1) } {
            Ok(Some(handle)) => handle,
            result => {
                #[cfg(feature = "debug-boot")]
                log::error!("[WELCOME-BOOT BIO FAIL] FIFO1 handle unavailable: {:?}", result.err());
                let _ = bio.de_init_core(core);
                let _ = bio.setup_io_config(unmap_our_bio_pins());
                let _ = bio.release_resources(grant.grant_id);
                return Err(TransportError::Io);
            }
        };
        let rx_handle = match unsafe { bio.get_core_handle(Fifo::Fifo2) } {
            Ok(Some(handle)) => handle,
            result => {
                #[cfg(feature = "debug-boot")]
                log::error!("[WELCOME-BOOT BIO FAIL] FIFO2 handle unavailable: {:?}", result.err());
                drop(tx_handle);
                let _ = bio.de_init_core(core);
                let _ = bio.setup_io_config(unmap_our_bio_pins());
                let _ = bio.release_resources(grant.grant_id);
                return Err(TransportError::Io);
            }
        };

        let mut tx = CoreCsr::from_handle(&tx_handle);
        let rx = CoreCsr::from_handle(&rx_handle);

        // BIO program bootstrap: mask, SCK, DATA, CS.
        tx.csr.wo(bio_bdma::SFR_TXF1, BIO_PIN_MASK);
        tx.csr.wo(bio_bdma::SFR_TXF1, CLOCK_MASK);
        tx.csr.wo(bio_bdma::SFR_TXF1, DATA_MASK);
        tx.csr.wo(bio_bdma::SFR_TXF1, CS_MASK);
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-BOOT BIO 07] FIFO handles mapped and BIO program bootstrapped");

        Ok(Self {
            bio,
            grant,
            core,
            _tx_handle: Some(tx_handle),
            _rx_handle: Some(rx_handle),
            tx,
            rx,
            iox,
            ticktimer,
            current_dc_data: false,
            busy_wait_sequence: 0,
            bio_completion_sequence: 0,
            last_normal_refresh_completed_ms: None,
            core_initialized: true,
            core_running: true,
            pins_mapped: true,
            gpio_mode: false,
            transaction_started_ms: None,
        })
    }

    /// Read-only diagnostic snapshot. No pins are reconfigured and no FIFO
    /// data is consumed, so the console can inspect a failed display safely.
    pub fn diagnostics(&self) -> (bool, u32, u32) {
        let busy_high = self.iox.get_gpio_pin_value(IoxPort::PB, 4) == IoxValue::High;
        let tx_level = self.tx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL1);
        let rx_level = self.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL2);
        (busy_high, tx_level, rx_level)
    }

    fn wait_bio_completion(&mut self) -> Result<(), TransportError> {
        self.bio_completion_sequence = self.bio_completion_sequence.saturating_add(1);
        let sequence = self.bio_completion_sequence;
        let start = self.ticktimer.elapsed_ms();
        #[cfg(feature = "debug-boot")]
        log::trace!("[WELCOME-BIO-FIFO {}] waiting for BIO completion token", sequence);
        loop {
            if self.rx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL2) != 0 {
                let token = self.rx.csr.r(bio_bdma::SFR_RXF2);
                let elapsed = self.ticktimer.elapsed_ms().saturating_sub(start);
                #[cfg(feature = "debug-boot")]
                log::trace!("[WELCOME-BIO-FIFO {}] completion token {:#x} after {}ms", sequence, token, elapsed);
                if token != 0x00a5 {
                    log::error!("[WELCOME-BIO-FIFO {}] unexpected token {:#x}", sequence, token);
                    return Err(TransportError::Io);
                }
                return Ok(());
            }
            let elapsed = self.ticktimer.elapsed_ms().saturating_sub(start);
            if elapsed >= FIFO_TIMEOUT_MS {
                #[cfg(feature = "debug-boot")]
                log::error!("[WELCOME-BIO-FIFO {}] TIMEOUT waiting for completion token after {}ms", sequence, elapsed);
                return Err(TransportError::BusyTimeout);
            }
            self.ticktimer.sleep_ms(1).map_err(|_| TransportError::Io)?;
        }
    }

    /// Host-to-BIO FIFO1 is eight words deep. Never write a full FIFO:
    /// writes are direct MMIO, not blocking Xous IPC, and overflow loses bytes.
    fn push_fifo1(&mut self, word: u32) -> Result<(), TransportError> {
        // Fast path: avoid a Ticktimer IPC for every byte when FIFO has room.
        if self.tx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL1) < 8 {
            self.tx.csr.wo(bio_bdma::SFR_TXF1, word);
            return Ok(());
        }
        let start = self.ticktimer.elapsed_ms();
        let mut spins = 0u32;
        loop {
            if self.tx.csr.rf(bio_bdma::SFR_FLEVEL_PCLK_REGFIFO_LEVEL1) < 8 {
                self.tx.csr.wo(bio_bdma::SFR_TXF1, word);
                return Ok(());
            }
            // The BIO core drains this FIFO independently. Poll MMIO locally;
            // only ask Ticktimer for a deadline occasionally, not per byte.
            spins = spins.wrapping_add(1);
            if spins & 0x3ff == 0
                && self.ticktimer.elapsed_ms().saturating_sub(start) >= FIFO_TIMEOUT_MS
            {
                return Err(TransportError::BusyTimeout);
            }
            core::hint::spin_loop();
        }
    }

    fn stop_bio_for_readback(&mut self) -> Result<(), TransportError> {
        // Preload the GPIO latches while BIO still owns the pins. The mux
        // switch then keeps CS low and SCK low without a spurious edge.
        self.iox.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 2, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 3, IoxValue::Low);
        if self.pins_mapped {
            // ClearOnly in this Xous revision clears bits where the supplied
            // mask is zero, hence the complement here. Do not disturb other
            // BIO pin mappings owned by other services.
            self.bio.setup_io_config(unmap_our_bio_pins()).map_err(|_| TransportError::Io)?;
            self.pins_mapped = false;
        }
        // Preload GPIO latches before selecting GPIO mux: CS remains asserted
        // low from the command phase; SCK idles low; SDA becomes an input.
        for (pin, dir) in [(0, IoxDir::Output), (2, IoxDir::Input), (3, IoxDir::Output)] {
            self.iox.setup_pin(IoxPort::PC, pin, Some(dir), Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable), Some(IoxEnable::Disable), None,
                Some(IoxDriveStrength::Drive2mA));
        }
        self.iox.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 3, IoxValue::Low);
        if self.core_running {
            self.bio.de_init_core(self.core).map_err(|_| TransportError::Io)?;
            self.core_running = false;
            self.core_initialized = false;
        }
        self.gpio_mode = true;
        self.transaction_started_ms = None;
        Ok(())
    }

    fn restart_bio_after_readback(&mut self) -> Result<(), TransportError> {
        // CS has already been released high by SoftSpiTransport. Restore
        // output latches before handing the three PC pins back to BIO.
        for pin in [0, 2, 3] {
            self.iox.setup_pin(IoxPort::PC, pin, Some(IoxDir::Output), Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable), Some(IoxEnable::Disable), None,
                Some(IoxDriveStrength::Drive2mA));
        }
        self.iox.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 2, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 3, IoxValue::High);

        self.bio.init_core(
            self.core,
            epaper_spi_kernel(),
            CoreConfig { clock_mode: ClockMode::TargetFreqInt(SPI_QUANTUM_HZ) },
        ).map_err(|_| TransportError::Io)?;
        self.core_initialized = true;
        self.bio.setup_io_config(IoConfig {
            mode: IoConfigMode::SetOnly,
            mapped: BIO_PIN_MASK,
            snap_outputs: None,
            sync_bypass: DATA_MASK | CS_MASK,
            ..IoConfig::default()
        }).map_err(|_| TransportError::Io)?;
        self.pins_mapped = true;
        self.bio.set_core_run_state(&self.grant, true);
        self.core_running = true;
        // The BIO program consumes these four words before its transaction loop.
        for word in [BIO_PIN_MASK, CLOCK_MASK, DATA_MASK, CS_MASK] {
            self.push_fifo1(word)?;
        }
        self.gpio_mode = false;
        Ok(())
    }

    fn flush_transfer(&mut self) -> Result<(), TransportError> {
        self.push_fifo1(CONTROL_FLUSH)?;
        self.wait_bio_completion()
    }

    fn send_control(&mut self, control: u32) -> Result<(), TransportError> {
        self.push_fifo1(control)?;
        if control == 0 {
            self.transaction_started_ms = Some(self.ticktimer.elapsed_ms());
        } else if control == 1 {
            self.wait_bio_completion()?;
            if let Some(start) = self.transaction_started_ms.take() {
                log::trace!("[WELCOME-BIO-SPI] CS transaction completed in {}ms",
                    self.ticktimer.elapsed_ms().saturating_sub(start));
            }
        }
        Ok(())
    }
}

impl SoftSpiIo for BioSpiIo {
    fn wait_normal_refresh_interval(&mut self) -> Result<(), TransportError> {
        let Some(last) = self.last_normal_refresh_completed_ms else {
            #[cfg(feature = "debug-boot")]
            log::debug!("[WELCOME-REFRESH] first normal F7 refresh; no prior completion to throttle");
            return Ok(());
        };
        let elapsed = self.ticktimer.elapsed_ms().saturating_sub(last);
        let remaining = MIN_NORMAL_REFRESH_INTERVAL_MS.saturating_sub(elapsed);
        if remaining != 0 {
            #[cfg(feature = "debug-boot")]
            log::info!(
                "[WELCOME-REFRESH] normal F7 cooldown: {}ms remaining ({}ms minimum)",
                remaining, MIN_NORMAL_REFRESH_INTERVAL_MS
            );
            self.ticktimer.sleep_ms(remaining as usize).map_err(|_| TransportError::Io)?;
        }
        Ok(())
    }

    fn record_normal_refresh_completed(&mut self) {
        self.last_normal_refresh_completed_ms = Some(self.ticktimer.elapsed_ms());
    }

    fn normal_refresh_timestamp(&self) -> Option<u64> {
        self.last_normal_refresh_completed_ms
    }

    fn set_normal_refresh_timestamp(&mut self, timestamp: Option<u64>) {
        self.last_normal_refresh_completed_ms = timestamp;
    }

    fn set_cs(&mut self, high: bool) -> Result<(), TransportError> {
        if self.gpio_mode {
            self.iox.set_gpio_pin_value(IoxPort::PC, 3, if high { IoxValue::High } else { IoxValue::Low });
            Ok(())
        } else {
            self.send_control(if high { 1 } else { 0 })
        }
    }

    fn set_dc(&mut self, data_mode: bool) -> Result<(), TransportError> {
        self.current_dc_data = data_mode;
        #[cfg(feature = "debug-boot")]
        log::trace!("[WELCOME-SPI] DC={}", if data_mode { "DATA" } else { "COMMAND" });
        self.iox.set_gpio_pin_value(
            IoxPort::PB,
            2,
            if data_mode { IoxValue::High } else { IoxValue::Low },
        );
        Ok(())
    }

    // SCK and DATA are driven by the BIO core, not by per-edge IOX IPC.
    fn set_sck(&mut self, high: bool) -> Result<(), TransportError> {
        if self.gpio_mode {
            self.iox.set_gpio_pin_value(IoxPort::PC, 0, if high { IoxValue::High } else { IoxValue::Low });
        }
        Ok(())
    }

    fn set_data_output(&mut self, high: bool) -> Result<(), TransportError> {
        if self.gpio_mode {
            self.iox.set_gpio_pin_value(IoxPort::PC, 2, if high { IoxValue::High } else { IoxValue::Low });
        }
        Ok(())
    }

    fn wait_transfer_complete(&mut self) -> Result<(), TransportError> {
        if self.gpio_mode { return Err(TransportError::Io); }
        self.flush_transfer()
    }

    fn set_data_input(&mut self, input: bool) -> Result<(), TransportError> {
        if input && !self.gpio_mode {
            self.stop_bio_for_readback()?;
        } else if !input && self.gpio_mode {
            self.restart_bio_after_readback()?;
        }
        Ok(())
    }

    fn read_data_input(&mut self) -> Result<bool, TransportError> {
        if !self.gpio_mode { return Err(TransportError::Io); }
        Ok(self.iox.get_gpio_pin_value(IoxPort::PC, 2) == IoxValue::High)
    }

    fn set_reset(&mut self, high: bool) -> Result<(), TransportError> {
        #[cfg(feature = "debug-boot")]
        log::debug!("[WELCOME-SPI] RESET={}", if high { "HIGH" } else { "LOW" });
        self.iox.set_gpio_pin_value(IoxPort::PB, 3, if high { IoxValue::High } else { IoxValue::Low });
        Ok(())
    }

    fn wait_busy_level(&mut self, high: bool, timeout_us: u64) -> Result<(), TransportError> {
        self.busy_wait_sequence = self.busy_wait_sequence.saturating_add(1);
        let sequence = self.busy_wait_sequence;
        let timeout_ms = timeout_us.saturating_add(999) / 1_000;
        let start = self.ticktimer.elapsed_ms();
        let initial = self.iox.get_gpio_pin_value(IoxPort::PB, 4) == IoxValue::High;
        #[cfg(feature = "debug-boot")]
        log::trace!(
            "[WELCOME-BUSY {}] wait PB4={} timeout={}ms initial={}",
            sequence, if high { "HIGH" } else { "LOW" }, timeout_ms, initial
        );
        if initial == high {
            log::trace!("[WELCOME-BIO-BUSY] target={} elapsed_ms=0", if high { "assert" } else { "release" });
            #[cfg(feature = "debug-boot")]
            log::trace!("[WELCOME-BUSY {}] satisfied immediately", sequence);
            return Ok(());
        }
        let mut poll_count = 0u8;
        loop {
            let is_high = self.iox.get_gpio_pin_value(IoxPort::PB, 4) == IoxValue::High;
            if is_high == high {
                let elapsed = self.ticktimer.elapsed_ms().saturating_sub(start);
                log::trace!("[WELCOME-BIO-BUSY] target={} elapsed_ms={}",
                    if high { "assert" } else { "release" }, elapsed);
                #[cfg(feature = "debug-boot")]
                log::trace!("[WELCOME-BUSY {}] reached {} after {}ms", sequence, if high { "HIGH" } else { "LOW" }, elapsed);
                return Ok(());
            }
            // PB4 sampling remains at 1ms cadence, but Ticktimer IPC is only
            // needed periodically for the deadline. The maximum timeout
            // overshoot is therefore bounded by seven polling intervals.
            poll_count = poll_count.wrapping_add(1);
            if poll_count & 0x07 == 0 {
                let elapsed = self.ticktimer.elapsed_ms().saturating_sub(start);
                if elapsed >= timeout_ms {
                    #[cfg(feature = "debug-boot")]
                    log::error!("[WELCOME-BUSY {}] TIMEOUT waiting {}; last PB4={}; elapsed={}ms", sequence, if high { "HIGH" } else { "LOW" }, is_high, elapsed);
                    return Err(TransportError::BusyTimeout);
                }
            }
            self.ticktimer.sleep_ms(1).map_err(|_| TransportError::Io)?;
        }
    }

    fn delay_us(&mut self, us: u32) {
        // Ticktimer has millisecond granularity. Never round the 5us readback
        // edge delay to 1ms; synchronous IOX IPC provides that short spacing.
        if us >= 1_000 {
            self.ticktimer.sleep_ms((us / 1_000) as usize).ok();
        }
    }

    fn transfer_bytes(&mut self, bytes: &[u8], _half_period_us: u32) -> Result<(), TransportError> {
        if self.gpio_mode { return Err(TransportError::Io); }
        #[cfg(feature = "debug-boot")]
        log::trace!(
            "[WELCOME-SPI] BIO transfer {} bytes mode={} first={:02X}",
            bytes.len(), if self.current_dc_data { "DATA" } else { "COMMAND" },
            bytes.first().copied().unwrap_or(0)
        );
        for &byte in bytes {
            // Marker bit 8 distinguishes a data byte (including 0x00) from
            // the CS control words 0 and 1 consumed by the BIO program.
            self.push_fifo1(0x100 | byte as u32)?;
        }
        log::trace!("[WELCOME-BIO-SPI] queued {} bytes", bytes.len());
        Ok(())
    }
}

impl Drop for BioSpiIo {
    fn drop(&mut self) {
        // Best-effort idle state before releasing the BIO lease.
        let _ = self.set_cs(true);
        self.iox.set_gpio_pin_value(IoxPort::PB, 2, IoxValue::High);
        self.iox.set_gpio_pin_value(IoxPort::PB, 3, IoxValue::High);
        if self.core_initialized {
            let _ = self.bio.de_init_core(self.core);
            self.core_initialized = false;
            self.core_running = false;
        }
        if self.pins_mapped {
            let _ = self.bio.setup_io_config(unmap_our_bio_pins());
            self.pins_mapped = false;
        }
        // Return the panel pins to safe GPIO idle levels before releasing the lease.
        for pin in [0, 2, 3] {
            self.iox.setup_pin(IoxPort::PC, pin, Some(IoxDir::Output), Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable), Some(IoxEnable::Disable), None,
                Some(IoxDriveStrength::Drive2mA));
        }
        self.iox.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 2, IoxValue::Low);
        self.iox.set_gpio_pin_value(IoxPort::PC, 3, IoxValue::High);
        // CoreCsr wraps the mapped CSR; replace it with a fresh wrapper only
        // after the BIO engine is stopped and pins are unmapped. Its underlying
        // handle is not an owning Rust allocation, so no zeroing is required.
        drop(self._tx_handle.take());
        drop(self._rx_handle.take());
        let _ = self.bio.release_resources(self.grant.grant_id);
    }
}
