# ITG/MPU6050 motion sensor — BaoBAB component notes

**Builder-reported marking:** `ITG/MPU6050`  
**Identified sensor family:** InvenSense MPU-6050-class six-axis IMU (three-axis accelerometer + three-axis gyroscope)  
**Breakout manufacturer/revision:** not established from the marking alone.  
**BaoBAB hardware test status:** module has been connected and its green LED is illuminated. This is consistent with board power, but is not proof of I2C communication. MicroPython identity and motion diagnostics are now the next bench step.

This note distinguishes the MPU-6050 IC specification from common GY-521-style breakout implementations. Clone boards may use different regulators, pull-up values and AD0 straps.

## 1. Direct answer: does it need 3.3V twice?

**No. The module gets one external 3.3V power wire.**

- Dabao 3V3 -> module VCC: one red wire.
- Dabao GND -> module GND: one black wire.
- Dabao GND -> module AD0: another short black logic strap to select address 0x68.
- Dabao PB12/SDA -> module SDA: green.
- Dabao PB11/SCL -> module SCL: blue.

AD0 is not a power pin. It is the I2C address-select input. Do not connect AD0 to a second 3.3V supply.

```text
Dabao 3V3 (physical pin 36) ---- RED ----> module VCC
Dabao GND (physical pin 3)  ---- BLACK --> module GND
Dabao GND (physical pin 3)  ---- BLACK --> module AD0 (LOW = address 0x68)
Dabao PB12 / SDA (pin 26)   ---- GREEN --> module SDA
Dabao PB11 / SCL (pin 27)   ---- BLUE ---> module SCL

Only ONE red 3.3V power feed goes to VCC.
AD0 is a logic input and is strapped LOW to GND in this build.
```

## 2. What the manufacturer's datasheet says

Primary source: [TDK/InvenSense MPU-6000/MPU-6050 Product Specification, Rev 3.4](https://invensense.tdk.com/wp-content/uploads/2015/02/MPU-6000-Datasheet1.pdf).

- MPU-6050 is a six-axis device integrating a three-axis gyroscope, a three-axis accelerometer and a temperature sensor.
- The **IC's VDD operating range is 2.375V to 3.46V**.
- The MPU-6050 has a separate **VLOGIC** digital-interface reference, specified from 1.71V up to VDD. VLOGIC must not exceed VDD.
- The IC pin **AD0** is the I2C slave-address least-significant bit. It is a digital input, not a supply.
- The manufacturer I2C address table specifies:
  - AD0 = 0: binary `1101000`, 7-bit address **0x68**.
  - AD0 = 1: binary `1101001`, 7-bit address **0x69**.
- I2C supports 100kHz Standard-mode and up to 400kHz Fast-mode.

The bare IC therefore has distinct VDD and VLOGIC supply domains. A GY-521-style breakout normally presents a single external VCC header pin and uses board-level power circuitry to provide the sensor rails. Do not confuse the breakout's VCC with the IC's bare VDD/VLOGIC pins, and do not confuse AD0 with a supply pin.

Useful datasheet sections: section 3 (supply range and differences); section 6.4 (I2C address table); section 7.1 (pin descriptions); section 10 (MPU-6050 logic levels).

## 3. Breakout header pins

A common GY-521-style breakout has this 8-pin header. Verify the actual silkscreen and pin order on this specific module before soldering; clones can differ.

| Module marking | Function | BaoBAB connection | Colour |
|---|---|---|---|
| VCC | Breakout supply input | Dabao 3V3 / physical pin 36 | Red |
| GND | Ground | Dabao GND / physical pin 3 | Black |
| SCL | I2C clock | PB11 / physical pin 27 | Blue |
| SDA | I2C data | PB12 / physical pin 26 | Green |
| XDA | Auxiliary I2C master data | Leave open | — |
| XCL | Auxiliary I2C master clock | Leave open | — |
| AD0 | I2C address LSB | GND for address 0x68 | Black |
| INT | Interrupt output | Leave open for initial polling | — |

### Important clone-board caveat

Common GY-521 schematics show an onboard 3.3V regulator, SDA/SCL pull-ups and an AD0 pull-down. That is representative, not proof of the exact circuit on this user's board. The builder's marking identifies the sensor family but does not identify the breakout regulator or clone revision.

Before permanent power-up:
1. Identify the regulator marking on this board, if present.
2. With the proposed 3.3V input applied, measure the regulated sensor rail if accessible; MPU-6050 VDD must remain between 2.375V and 3.46V.
3. Measure SDA/SCL idle HIGH relative to module GND; these must be safe for Dabao (approximately 3.3V, never 5V).
4. Verify AD0 continuity to GND.
5. Check the pull-ups on this board and the DRV2605L board; parallel pull-ups combine, and clone resistor values vary.

## 4. BaoBAB shared I2C bus

Dabao I2C0:
- PB12 / physical pin 26 = SDA.
- PB11 / physical pin 27 = SCL.
- Initial frequency: 100kHz.

| Device | Address | Configuration |
|---|---:|---|
| DRV2605L haptic controller | 0x5A | Already identified in user's MicroPython session |
| ITG/MPU6050 | 0x68 | AD0 tied LOW to GND in current wiring |
| Separate DS3231, only if actually fitted | 0x68 | Would conflict; set MPU AD0 HIGH to change MPU address to 0x69 |

The standard Waveshare 2.13-inch e-Paper HAT V4 manual/schematic used in BaoBAB does not show an onboard DS3231 RTC. Do not assume HAT P1 pins 3 and 5 connect to an RTC.

## 5. MicroPython first test

Register definitions from the official register map:
- WHO_AM_I: register 0x75 (read-only). Returns 0x68 for the MPU-6050 family, regardless of AD0. It identifies the device family, not which address strap is selected.
- PWR_MGMT_1: register 0x6B. The sensor powers up asleep; clear the SLEEP bit to enable measurements.
- ACCEL_XOUT_H: register 0x3B. A 14-byte burst contains accelerometer XYZ, temperature and gyroscope XYZ as big-endian signed 16-bit values.

The user's Baochip MicroPython session successfully created `machine.I2C(0, freq=100000)` and read the DRV2605L with `readfrom_mem`. Once the MPU is wired, begin with:

```python
from machine import I2C
i2c = I2C(0, freq=100000)
who = i2c.readfrom_mem(0x68, 0x75, 1)[0]
print("WHO_AM_I:", hex(who))
print("Expected:", who == 0x68)
```

Then wake the device and read a sample:

```python
import time
i2c.writeto_mem(0x68, 0x6B, bytes([0x00]))
time.sleep_ms(100)
raw = i2c.readfrom_mem(0x68, 0x3B, 14)
print("14-byte sensor sample:", [hex(v) for v in raw])
```

A stationary, approximately level sensor should show gravity mostly on one accelerometer axis, depending on mounting orientation. Gyroscope readings include bias/noise and need not be exactly zero. Decode adjacent byte pairs as big-endian signed 16-bit values before converting units. Calibrate offsets and confirm axis orientation before using sensor values in gameplay.

Do not change calibration, full-scale ranges or DMP settings in the initial smoke test.

## 6. BaoBAB verification checklist

- [x] Builder reports ITG/MPU6050 marking.
- [x] Manufacturer datasheet reviewed for VDD, VLOGIC, AD0 and I2C addresses.
- [x] Address plan checked against existing DRV2605L at 0x5A.
- [ ] Exact breakout regulator IC and revision identified.
- [ ] Module VCC and regulated sensor-rail voltage measured.
- [ ] SDA/SCL pull-up HIGH level and combined resistance checked.
- [ ] AD0-to-GND continuity checked.
- [x] WHO_AM_I read returned 0x68 on the Baochip MicroPython I2C0 bus.
- [x] PWR_MGMT_1 changed from 0x40 (sleep) to 0x01 (awake) and read back correctly.
- [x] Default CONFIG, SMPLRT_DIV, GYRO_CONFIG and ACCEL_CONFIG were read; gyro/accel ranges were 0x00 (default ±250 dps / ±2g).
- [x] 14-byte sensor burst returned plausible signed accelerometer, temperature and gyroscope values.
- [x] Two movement snapshots showed substantial raw acceleration changes; controlled per-axis validation remains pending.
- [ ] Offset calibration and axis mapping documented.

## References

1. TDK/InvenSense, [MPU-6000/MPU-6050 Product Specification, PS-MPU-6000A-00, Rev 3.4](https://invensense.tdk.com/wp-content/uploads/2015/02/MPU-6000-Datasheet1.pdf).
2. TDK/InvenSense, [MPU-6000/MPU-6050 Register Map and Descriptions, RM-MPU-6000A-00, Rev 4.2](https://invensense.tdk.com/wp-content/uploads/2015/02/MPU-6000-Register-Map.pdf).
3. Brno University of Technology, Maroš Roman, 2024, [Applicability of Low-Cost Picosatellites, Appendix B — GY-521 module schematic](https://www.vut.cz/www_base/zav_prace_soubor_verejne.php?file_id=268035). Representative schematic only; not proof every clone matches the user's board.
4. Baochip, [Dabao physical pinout](https://github.com/baochip/dabao/blob/main/docs/pinout/pins.csv).
