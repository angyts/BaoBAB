# MPU-6050 driver / SDK design notes

Status: research and hardware bring-up plan; **not an implemented SDK**.

## 1. Hardware identity and integration

- Module marking reported by builder: `ITG/MPU6050`.
- Sensor family: InvenSense/TDK MPU-6050, six-axis IMU: 3-axis accelerometer, 3-axis gyroscope, temperature sensor.
- Breakout PCB vendor/revision and exact regulator/pull-up implementation are unknown. Do not infer clone circuitry from the IC marking or from a generic GY-521 schematic.
- Dabao I2C0: PB12/SDA (physical pin 26), PB11/SCL (physical pin 27), start at 100 kHz.
- Current address strap: AD0 -> GND, 7-bit address 0x68.
- Existing DRV2605L: address 0x5A. No address collision.
- Standard Waveshare HAT V4 in this project has no documented DS3231. If a separate DS3231 at 0x68 is later installed, set MPU AD0 HIGH to use 0x69.
- Green module LED is only a visual power indication until its circuit is identified; it does not prove sensor identity or a working I2C link.

## 2. Manufacturer specifications

Primary documents:
- [MPU-6000/MPU-6050 Product Specification, Rev 3.4](https://d229kd5ey79jzj.cloudfront.net/974/MPU-6000-Datasheet1.pdf)
- [MPU-6000/MPU-6050 Register Map, Rev 4.2](https://hw101.tbs1.de/mpu6050/doc/MPU-6000-6050-Register-Map.pdf)

Key points:
- IC VDD operating range: 2.375–3.46 V.
- MPU-6050 VLOGIC reference: 1.71 V up to VDD; never above VDD.
- AD0 is the I2C address LSB, not a supply pin: LOW=0x68, HIGH=0x69.
- 16-bit signed two's-complement sensor outputs.
- Accelerometer full-scale: ±2/±4/±8/±16 g; sensitivity 16384/8192/4096/2048 LSB/g.
- Gyroscope full-scale: ±250/±500/±1000/±2000 degrees/s; sensitivity 131/65.5/32.8/16.4 LSB/(degree/s).
- Temperature conversion: degrees C = TEMP_OUT / 340 + 36.53.
- Data burst 0x3B..0x48 (14 bytes): accel X/Y/Z, temperature, gyro X/Y/Z, big-endian.
- WHO_AM_I register 0x75 returns 0x68 for MPU-6050 identity regardless of AD0 strap.
- PWR_MGMT_1 0x6B powers up with SLEEP set (reset value 0x40). Write 0x01 to wake and select PLL with X-gyro reference.
- Default full-scale configuration is ±250 dps and ±2g (GYRO_CONFIG 0x1B = 0, ACCEL_CONFIG 0x1C = 0). Always read these before applying conversion factors.
- Register map includes self-test bits in GYRO_CONFIG and ACCEL_CONFIG, but do not enable them during the first smoke test.

## 3. Breakout electrical qualification

Before connecting this module in parallel with other I2C boards:
1. Confirm the actual module header labels and orientation.
2. Confirm Dabao 3V3 -> module VCC and common GND.
3. Confirm AD0-to-GND continuity for address 0x68.
4. Measure module sensor rail if accessible. The IC VDD must remain within 2.375–3.46 V. The exact breakout's regulator is not identified.
5. Measure SDA/SCL idle-high levels at the module. They must be safe for Dabao; reject a 5 V pull-up.
6. Inspect pull-up resistors on MPU board and DRV2605L board; their parallel equivalent may be too strong. Record measured equivalent resistance.
7. Check module temperature after a short powered idle period; disconnect if it heats unexpectedly.

## 4. Diagnostic phases

### Phase A — identity and bus
- Use `machine.I2C(0, freq=100000)`.
- Read WHO_AM_I at address 0x68, register 0x75; expect 0x68.
- Do not rely on `I2C.scan()` alone. A board port may fail to propagate NACK status; register-content validation is stronger.
- Repeat reads and record stable identity.

### Phase B — wake and configuration
- Read PWR_MGMT_1 (0x6B), PWR_MGMT_2 (0x6C), CONFIG (0x1A), SMPLRT_DIV (0x19), GYRO_CONFIG (0x1B), ACCEL_CONFIG (0x1C), USER_CTRL (0x6A).
- Write PWR_MGMT_1=0x01 to wake using X-gyro PLL, wait 100 ms, read back.
- Do not change ranges, filters or self-test bits in initial diagnostics.
- Confirm default GYRO_CONFIG and ACCEL_CONFIG are zero before using ±250 dps and ±2g scale factors.

### Phase C — data sanity
- Read 14 bytes from 0x3B.
- Decode seven signed big-endian 16-bit integers.
- Stationary/level: acceleration magnitude near 1g, gravity primarily on one axis; gyro has bias/noise and need not be zero.
- Rotate each axis separately; confirm the corresponding acceleration/gyro channels respond.
- Take a short sample series and compare min/max/variation. Avoid long REPL loops that may block the console.
- Temperature estimate uses 340 LSB/°C and 36.53°C offset.

### Phase D — self-test and performance (later)
- Only after stable raw data, run the manufacturer self-test sequence using the exact register map and factory trim calculations.
- Capture baseline samples, enable accel/gyro self-test bits, capture stimulated samples, calculate response deltas, and compare against factory trim limits.
- Do not guess a generic percentage pass threshold; implement the datasheet's factory-trim calculation and revision-specific acceptance criteria.
- Characterize noise, bias, axis alignment, sample-rate stability, temperature and vibration sensitivity.
- Verify data-ready interrupt and FIFO only after basic polling is stable.
- DMP firmware/features are separate scope; do not claim DMP support from raw I2C reads.

## 5. Proposed reusable API

Keep transport independent from sensor register logic, following BaoBAB's DRV2605L split between a low-level register API and component command/test layer.

Suggested public API:
- `Mpu6050::new(bus, address)`
- `probe() -> Result<DeviceIdentity>`
- `read_register(reg)`, `write_register(reg, value)`
- `read_raw() -> Result<RawSample>`
- `read_scaled() -> Result<ScaledSample>`
- `configure(AccelRange, GyroRange, Dlpf, SampleRate)`
- `set_sleep(bool)`
- `reset_signal_paths()`
- `self_test() -> Result<SelfTestReport>` (later, datasheet-exact)
- `calibrate(samples) -> Result<Offsets>` (later, explicit stationarity check)
- Optional FIFO/data-ready APIs only after tested.

Types:
- `RawSample { accel: [i16;3], temperature: i16, gyro: [i16;3] }`
- `ScaledSample { accel_g: [f32;3], temperature_c: f32, gyro_dps: [f32;3] }`
- `AccelRange { G2, G4, G8, G16 }`
- `GyroRange { Dps250, Dps500, Dps1000, Dps2000 }`
- Explicit `Error` variants for bus transport, unexpected WHO_AM_I, invalid config, readback mismatch, self-test failure and not-ready/stale sample.

SDK design requirements:
- Never assume a clone breakout's regulator or pull-up values.
- Do not write reserved register bits; use read-modify-write for shared config fields.
- Read back critical config writes.
- Bound retries/timeouts at the transport layer where supported.
- Avoid hidden background polling in the first implementation; caller owns sampling cadence.
- Keep raw and scaled APIs separate.
- Keep calibration explicit and persist calibration only with board orientation metadata.
- Do not enable self-test, FIFO or DMP as side effects of `new()`.
- Test register parsing and scaling with host unit tests and known byte vectors.
- Hardware acceptance must record exact MicroPython/Xous firmware build, bus frequency, address, WHO_AM_I, measured voltages, register values, static samples and movement response.

## 6. BaoBAB examples to follow

- `component-tests/drv2605l/probe.rs`: transport-independent probe trait and explicit device-ID validation.
- `component-tests/drv2605l/haptic_api.rs`: low-level register transport, explicit error types, readback checks, safe shutdown and separation of component command interface.
- `component-tests/drv2605l/TEST_RESULTS.md`: bench log records exact identity/status bytes, repeatability and subjective actuator results separately.
- `component-tests/epaper/micropython/epaper_v4.py`: transport injection and separation between transport, protocol and framebuffer.
- `component-tests/max98357a/RESEARCH_NOTES.md`: research-first approach and separation between hardware facts, hypotheses and tests.

## 7. Current acceptance status

- [x] Sensor marking reported by builder.
- [x] Datasheet and register map reviewed.
- [x] Address plan checked against DRV2605L.
- [x] MicroPython diagnostic script prepared.
- [x] WHO_AM_I = 0x68 on Baochip MicroPython hardware.
- [ ] Repeated stable identity reads (ten WHO_AM_I reads; not yet captured for MPU).
- [ ] Correct VCC and sensor-rail voltage measured.
- [ ] SDA/SCL idle voltage and pull-up equivalent measured.
- [x] Wake operation: PWR_MGMT_1 0x40 -> 0x01 readback.
- [x] Default configuration readback: CONFIG 0x00, SMPLRT_DIV 0x00, GYRO_CONFIG 0x00, ACCEL_CONFIG 0x00, USER_CTRL 0x00.
- [x] Plausible raw accelerometer/temperature/gyroscope burst.
- [x] Motion caused substantial changes in raw acceleration snapshots; controlled individual X/Y/Z axis validation remains pending.
- [ ] Datasheet self-test passes.
- [ ] Noise, bias, sample-rate and FIFO/interrupt qualification.

