//! Runtime-selected e-paper transport. GPIO remains the known-good fallback;
//! BIO is an explicit performance experiment until physically qualified.
use crate::{bio_spi::BioSpiIo, gpio_spi::GpioSpiIo};
use baobab_welcome::epaper::TransportError;
use baobab_welcome::softspi::SoftSpiIo;

pub enum DisplayIo {
    Gpio(GpioSpiIo),
    Bio(BioSpiIo),
}
impl DisplayIo {
    pub fn gpio(timer: ticktimer::Ticktimer) -> Result<Self,TransportError> {
        Ok(Self::Gpio(GpioSpiIo::new(timer)?))
    }
    pub fn bio(timer: ticktimer::Ticktimer) -> Result<Self,TransportError> {
        Ok(Self::Bio(BioSpiIo::new(timer)?))
    }
    pub fn diagnostics(&self)->(bool,u32,u32) {
        match self {
            Self::Gpio(io)=>io.diagnostics(),
            Self::Bio(io)=>io.diagnostics(),
        }
    }
    pub fn backend_name(&self)->&'static str {
        match self {Self::Gpio(_)=>"GPIO",Self::Bio(_)=>"BIO"}
    }
}
impl SoftSpiIo for DisplayIo {
    fn wait_normal_refresh_interval(&mut self)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.wait_normal_refresh_interval(),Self::Bio(io)=>io.wait_normal_refresh_interval()}
    }
    fn record_normal_refresh_completed(&mut self){
        match self {Self::Gpio(io)=>io.record_normal_refresh_completed(),Self::Bio(io)=>io.record_normal_refresh_completed()}
    }
    fn normal_refresh_timestamp(&self)->Option<u64>{
        match self {Self::Gpio(io)=>io.normal_refresh_timestamp(),Self::Bio(io)=>io.normal_refresh_timestamp()}
    }
    fn set_normal_refresh_timestamp(&mut self,timestamp:Option<u64>){
        match self {Self::Gpio(io)=>io.set_normal_refresh_timestamp(timestamp),Self::Bio(io)=>io.set_normal_refresh_timestamp(timestamp)}
    }
    fn set_cs(&mut self,v:bool)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.set_cs(v),Self::Bio(io)=>io.set_cs(v)}
    }
    fn set_dc(&mut self,v:bool)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.set_dc(v),Self::Bio(io)=>io.set_dc(v)}
    }
    fn set_sck(&mut self,v:bool)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.set_sck(v),Self::Bio(io)=>io.set_sck(v)}
    }
    fn set_data_output(&mut self,v:bool)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.set_data_output(v),Self::Bio(io)=>io.set_data_output(v)}
    }
    fn set_reset(&mut self,v:bool)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.set_reset(v),Self::Bio(io)=>io.set_reset(v)}
    }
    fn wait_busy_level(&mut self,high:bool,timeout_us:u64)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.wait_busy_level(high,timeout_us),Self::Bio(io)=>io.wait_busy_level(high,timeout_us)}
    }
    fn delay_us(&mut self,us:u32){
        match self {Self::Gpio(io)=>io.delay_us(us),Self::Bio(io)=>io.delay_us(us)}
    }
    fn set_data_input(&mut self,input:bool)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.set_data_input(input),Self::Bio(io)=>io.set_data_input(input)}
    }
    fn read_data_input(&mut self)->Result<bool,TransportError>{
        match self {Self::Gpio(io)=>io.read_data_input(),Self::Bio(io)=>io.read_data_input()}
    }
    fn wait_transfer_complete(&mut self)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.wait_transfer_complete(),Self::Bio(io)=>io.wait_transfer_complete()}
    }
    fn transfer_bytes(&mut self,bytes:&[u8],half_period_us:u32)->Result<(),TransportError>{
        match self {Self::Gpio(io)=>io.transfer_bytes(bytes,half_period_us),Self::Bio(io)=>io.transfer_bytes(bytes,half_period_us)}
    }
}
