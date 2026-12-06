//! Diagnostic GPIO baseline. Only run in minimal image with exclusive display
//! pins and no BIO display owner. Per-edge IPC is deliberately slow; this is
//! not the production transport. No raw register mapping or BIO claims.
use bao1x_api::{IoSetup,IoxHal,IoxPort,IoxDir,IoxFunction,IoxEnable,IoxDriveStrength,IoxValue};
use baobab_welcome::epaper::{TransportError,MIN_NORMAL_REFRESH_INTERVAL_MS};
use baobab_welcome::softspi::SoftSpiIo;
use ticktimer::Ticktimer;

pub struct GpioSpiIo {
    io: IoxHal,
    timer: Ticktimer,
    last_full: Option<u64>,
}
impl GpioSpiIo {
    pub fn new(timer: Ticktimer) -> Result<Self,TransportError> {
        let io=IoxHal::new();
        // Same input-first setup and output latch preload as the physically
        // working epapervendor PC2 adapter. CS and RESET high; DC/SDA/SCK low.
        for (port,pin,output,high) in [
            (IoxPort::PC,3,true,true),(IoxPort::PB,3,true,true),
            (IoxPort::PB,2,true,false),(IoxPort::PC,2,true,false),
            (IoxPort::PC,0,true,false),(IoxPort::PB,4,false,false),
        ] {
            io.setup_pin(port,pin,Some(IoxDir::Input),Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable),Some(IoxEnable::Disable),
                Some(IoxEnable::Disable),Some(IoxDriveStrength::Drive2mA));
            if output {
                io.set_gpio_pin_value(port,pin,if high {IoxValue::High}else{IoxValue::Low});
                io.setup_pin(port,pin,Some(IoxDir::Output),None,None,None,None,None);
                if (io.get_gpio_pin_value(port,pin)==IoxValue::High)!=high {
                    return Err(TransportError::Io);
                }
            }
        }
        // Exercise both levels with CS inactive, as in the qualified vendor test.
        for (port,pin) in [(IoxPort::PB,2),(IoxPort::PC,2),(IoxPort::PC,0)] {
            for high in [false,true] {
                io.set_gpio_pin_value(port,pin,if high {IoxValue::High}else{IoxValue::Low});
                timer.sleep_ms(2).map_err(|_|TransportError::Io)?;
                if (io.get_gpio_pin_value(port,pin)==IoxValue::High)!=high {
                    io.set_gpio_pin_value(IoxPort::PC,0,IoxValue::Low);
                    io.set_gpio_pin_value(IoxPort::PC,3,IoxValue::High);
                    return Err(TransportError::Io);
                }
            }
            io.set_gpio_pin_value(port,pin,IoxValue::Low);
        }
        log::info!("[WELCOME-GPIO] PC2 SDA / PC0 SCK / PB2 DC high-low readback passed");
        Ok(Self{io,timer,last_full:None})
    }
    pub fn diagnostics(&self) -> (bool, u32, u32) {
        let busy = self.io.get_gpio_pin_value(IoxPort::PB, 4) == IoxValue::High;
        (busy, 0, 0)
    }

    fn put(&self,port:IoxPort,pin:u8,high:bool) {
        self.io.set_gpio_pin_value(port,pin,if high {IoxValue::High}else{IoxValue::Low});
    }
    pub fn diagnostics(&self)->(bool,u32,u32) {
        (self.io.get_gpio_pin_value(IoxPort::PB,4)==IoxValue::High,0,0)
    }
}
impl SoftSpiIo for GpioSpiIo {
    fn set_cs(&mut self,v:bool)->Result<(),TransportError>{self.put(IoxPort::PC,3,v);Ok(())}
    fn set_dc(&mut self,v:bool)->Result<(),TransportError>{self.put(IoxPort::PB,2,v);Ok(())}
    fn set_sck(&mut self,v:bool)->Result<(),TransportError>{self.put(IoxPort::PC,0,v);Ok(())}
    fn set_data_output(&mut self,v:bool)->Result<(),TransportError>{self.put(IoxPort::PC,2,v);Ok(())}
    fn set_reset(&mut self,v:bool)->Result<(),TransportError>{self.put(IoxPort::PB,3,v);Ok(())}
    fn delay_us(&mut self,us:u32){
        // Xous Ticktimer has millisecond granularity. Sub-ms edge spacing is
        // provided by synchronous IOX IPC latency; never round each SPI edge
        // up to a 1ms sleep. Preserve explicit reset/settle/sleep delays.
        if us>=1000 {let _=self.timer.sleep_ms((us as usize)/1000);}
    }
    fn wait_busy_level(&mut self,high:bool,timeout_us:u64)->Result<(),TransportError>{
        let start=self.timer.elapsed_ms();
        let limit=(timeout_us+999)/1000;
        loop {
            if (self.io.get_gpio_pin_value(IoxPort::PB,4)==IoxValue::High)==high {return Ok(());}
            if self.timer.elapsed_ms().saturating_sub(start)>=limit {return Err(TransportError::BusyTimeout);}
            self.timer.sleep_ms(1).map_err(|_|TransportError::Io)?;
        }
    }
    fn set_data_input(&mut self, input: bool) -> Result<(), TransportError> {
        if input {
            self.io.setup_pin(IoxPort::PC,2,Some(IoxDir::Input),Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable),Some(IoxEnable::Disable),Some(IoxEnable::Disable),
                Some(IoxDriveStrength::Drive2mA));
        } else {
            self.io.setup_pin(IoxPort::PC,2,Some(IoxDir::Output),Some(IoxFunction::Gpio),
                Some(IoxEnable::Enable),Some(IoxEnable::Disable),Some(IoxEnable::Disable),
                Some(IoxDriveStrength::Drive2mA));
        }
        Ok(())
    }
    fn read_data_input(&mut self) -> Result<bool,TransportError> {
        Ok(self.io.get_gpio_pin_value(IoxPort::PC,2)==IoxValue::High)
    }
    fn transfer_bytes(&mut self,bytes:&[u8],_half_period_us:u32)->Result<(),TransportError>{
        // Keep SDA (PC2) and SCK (PC0) as separate signals. The previous
        // bank write used mask 0b0101 and therefore changed PC0 at the same
        // time as PC2, creating an unintended clock edge while setting data.
        // Match MicroPython: set SDA while SCK is low, then pulse SCK high/low.
        // IOX call latency determines the actual clock rate; this is a
        // correctness baseline, not a claimed 100 kHz implementation.
        self.io.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::Low);
        for &byte in bytes {
            for bit in (0..8).rev() {
                let data = if byte & (1 << bit) != 0 {
                    IoxValue::High
                } else {
                    IoxValue::Low
                };
                self.io.set_gpio_pin_value(IoxPort::PC, 2, data);
                self.io.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::High);
                self.io.set_gpio_pin_value(IoxPort::PC, 0, IoxValue::Low);
            }
        }
        Ok(())
    }
    fn wait_normal_refresh_interval(&mut self)->Result<(),TransportError>{
        if let Some(last)=self.last_full {
            let remaining=MIN_NORMAL_REFRESH_INTERVAL_MS.saturating_sub(self.timer.elapsed_ms().saturating_sub(last));
            if remaining!=0 {self.timer.sleep_ms(remaining as usize).map_err(|_|TransportError::Io)?;}
        }
        Ok(())
    }
    fn record_normal_refresh_completed(&mut self){self.last_full=Some(self.timer.elapsed_ms());}

    fn normal_refresh_timestamp(&self) -> Option<u64> {
        self.last_full
    }

    fn set_normal_refresh_timestamp(&mut self, timestamp: Option<u64>) {
        self.last_full = timestamp;
    }
}
impl Drop for GpioSpiIo {
    fn drop(&mut self){self.put(IoxPort::PC,3,true);self.put(IoxPort::PC,0,false);self.put(IoxPort::PB,3,true);}
}
