# Hardware BOM — BaoBAB prototype

**Status updated 2026-12-12.** This inventory records the actual prototype parts and current verification status. It does not imply that combined-power operation or every peripheral has been validated.

| Component | Purpose | Current identification / status |
|---|---|---|
| Baochip-1x Dabao | Main SoC board | Present; use official [Dabao pinout](https://github.com/baochip/dabao/blob/main/docs/pinout/pins.csv) |
| Waveshare 2.13-inch e-Paper HAT V4 | Monochrome display | Builder supplied the [standard 2.13-inch HAT manual](https://www.waveshare.com/wiki/2.13inch_e-Paper_HAT_Manual); do not conflate with HAT+ LSK4 |
| 7.5 mm five-way SMD joystick | Navigation | Present; six terminals (three on each side) reported by builder; COM/contact arrangement still requires continuity map |
| Four 2-terminal tactile push buttons | Back / confirm / menu / cancel | Present; current 2x5 matrix uses PB5/PB1 rows and PC12/PC9/PC7/PC1/PB14 columns |
| MAX98357A breakout | I2S digital amplifier | Present; BIO I2S transfer completed but user reported no audible sound; live waveforms unmeasured |
| PAM8302A analogue Class-D amplifier | Beeps / PWM audio | Purple breakout acquired; builder reports connected using PB13 (physical pin 16). Exact schematic, coupling, power budget, pinmux and audible output unverified; old I2S amplifier retained |
| 4.7 kΩ-class resistors (2) | Audio attenuation / spare | Both measured approximately 4.5 kΩ; one used in series with A+ |
| 220 Ω resistor (1) | Audio attenuation | Measured 220 Ω; A+ to common ground |
| Salvaged speaker candidates (4) | Analogue amplifier output | Top to bottom measured 7.6 Ω, 8.0 Ω, unknown, 8.8 Ω DC; second selected for initial test; ratings unknown |
| Ceramic capacitors | Future PWM filtering | Available assortment; values not confirmed; none specified in initial divider wiring |
| Salvaged miniature speaker | Voice output | Disconnected DC resistance measured 8.7 ohms; nominal impedance/power rating not confirmed from marking |
| DRV2605L breakout | I2C haptic controller | Present; previously identified successfully and user reported motor vibration |
| 1027 coin ERM vibration motor | Haptic actuator | Present; voltage/current rating and combined regulator headroom still to verify |
| ITG/MPU6050 motion breakout (GY-521-style header expected) | 3-axis accelerometer + 3-axis gyroscope | Builder reports ITG/MPU6050 marking. Exact breakout revision/regulator/pull-ups unverified. See [component note](../component-tests/mpu6050/README.md). Planned: one 3V3 feed to VCC; AD0 to GND for address 0x68. Not yet tested on shared I2C bus |
| RTC | Timekeeping | No RTC appears in the standard HAT V4 manual/schematic supplied. Treat any RTC as a separate module until its actual part number/board is identified |
| 2.54 mm perfboard, headers, insulated wire | Prototype wiring | Present; colour convention documented in [hardware/WIRING_PLAN.md](WIRING_PLAN.md) |
| Multimeter | Electrical checks | Required for continuity, resistance and voltage checks |

## Power and assembly

- The spare Dabao 3.3 V regulator capacity has not been verified. Keep module power branches removable and bring devices up individually.
- Do not connect 5 V to the MAX98357A, DRV2605L or GY-521 in this prototype plan.
- Power off before soldering or changing connections.
- Verify 3V3-to-GND, 5V-to-GND and 5V-to-3V3 isolation before power-on.
- Do not ground either amplifier speaker output or connect the two amplifiers' outputs together.
- The current button matrix reserves PB1/PB5 and PC12/PC9/PC7/PC1/PB14. PB13 is the newly connected analogue audio signal, formerly UART2 RX; firmware ownership must be verified before driving. See [current wiring plan](WIRING_PLAN.md).
