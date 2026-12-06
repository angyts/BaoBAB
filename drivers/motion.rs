use bao1x_api::{I2cApi, I2cResult};
use bao1x_hal::i2c::I2c;
use ticktimer::Ticktimer;
const ADDRESS: u8 = 0x68;
pub fn sample(timer: &Ticktimer) -> Result<[i16; 7], ()> {
    let mut bus = I2c::new();
    let mut id = [0u8; 1];
    if !matches!(bus.i2c_read(ADDRESS, 0x75, &mut id, false), Ok(I2cResult::Ack(1))) || id[0] != 0x68 { return Err(()); }
    let mut power = [0u8; 1];
    if !matches!(bus.i2c_read(ADDRESS, 0x6b, &mut power, false), Ok(I2cResult::Ack(1))) { return Err(()); }
    if !matches!(bus.i2c_write(ADDRESS, 0x6b, &[0x01]), Ok(I2cResult::Ack(1))) { return Err(()); }
    let result = (|| {
        timer.sleep_ms(100).map_err(|_| ())?;
        let mut raw = [0u8; 14];
        if !matches!(bus.i2c_read(ADDRESS, 0x3b, &mut raw, false), Ok(I2cResult::Ack(14))) { return Err(()); }
        let mut values = [0i16; 7];
        for (i, value) in values.iter_mut().enumerate() { *value = i16::from_be_bytes([raw[2*i], raw[2*i+1]]); }
        Ok(values)
    })();
    if !matches!(bus.i2c_write(ADDRESS, 0x6b, &power), Ok(I2cResult::Ack(1))) { return Err(()); }
    result
}
