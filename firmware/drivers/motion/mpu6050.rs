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

 /// Bounded movement smoke test at the documented default +/-2g range.
 /// This is not calibration or full per-axis qualification.
pub fn movement(timer: &Ticktimer) -> Result<bool, ()> {
    movement_with_progress(timer, |_, _, _, _| {})
}

pub fn movement_with_progress(timer: &Ticktimer, mut progress: impl FnMut(u8, bool, u8, u8)) -> Result<bool, ()> {
    let mut bus = I2c::new();
    let mut config = [0u8; 1];
    if !matches!(bus.i2c_read(ADDRESS, 0x1c, &mut config, false), Ok(I2cResult::Ack(1))) || config[0] & 0x18 != 0 { return Err(()); }
    let first = sample(timer)?;
    let mut gravity_seen = false;
    let mut accel_axes = 0u8;
    let mut gyro_axes = 0u8;
    let mut gyro_config = [0u8;1];
    if !matches!(bus.i2c_read(ADDRESS, 0x1b, &mut gyro_config, false), Ok(I2cResult::Ack(1))) || gyro_config[0] & 0x18 != 0 { return Err(()); }
    for step in 0..40u8 {
        let values = sample(timer)?;
        let norm: i64 = values[..3].iter().map(|&v| i64::from(v)*i64::from(v)).sum();
        gravity_seen |= norm >= 11468i64.pow(2) && norm <= 21299i64.pow(2);
        for i in 0..3 {
            if (i32::from(values[i])-i32::from(first[i])).abs() >= 4096 { accel_axes |= 1 << i; }
            if (i32::from(values[i+4])-i32::from(first[i+4])).abs() >= 2620 { gyro_axes |= 1 << i; }
        }
        if (step + 1) % 10 == 0 { progress(step + 1, gravity_seen, accel_axes, gyro_axes); }
        timer.sleep_ms(100).map_err(|_| ())?;
    }
    log::info!("[WELCOME-MOTION] gravity_range_seen={} accel_axes={:03b} gyro_axes={:03b}", gravity_seen, accel_axes, gyro_axes);
    Ok(gravity_seen && accel_axes == 7 && gyro_axes == 7)
}


/// Experimental register-status probe for the existing unwired INT pin.
/// Read only: does not assume motion detection has been configured.
pub fn motion_status_probe() -> Result<(u8, u8, u8), ()> {
    let mut bus = I2c::new();
    let mut read = |reg| -> Result<u8, ()> {
        let mut value = [0u8; 1];
        if matches!(bus.i2c_read(ADDRESS, reg, &mut value, false), Ok(I2cResult::Ack(1))) {
            Ok(value[0])
        } else { Err(()) }
    };
    if read(0x75)? != 0x68 { return Err(()); }
    let power = read(0x6b)?;
    let enabled = read(0x38)?;
    let status = read(0x3a)?;
    Ok((power, enabled, status))
}
