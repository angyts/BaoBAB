# Current BaoBAB wiring

The active product uses the blue V1.5 e-paper adapter, BIO button matrix, DRV2605L and MPU6050. Historical wiring and audio experiments are preserved in [the original wiring record](../archive/hardware/WIRING_PLAN_2026-12-12.md). Do not use historical HAT or PWM mappings for this assembly.

| Function | GPIO | Dabao physical pin |
|---|---|---:|
| Display SCK | PC0 | 14 |
| Display SDA | PC2 | 11 |
| Display CS1 | PC3 | 10 |
| Display DC | PB2 | 31 |
| Display RESET | PB3 | 32 |
| Display BUSY | PB4 | 34 |
| Button row 1 | PB5 | 35 |
| Button row 2 | PB1 | 29 |
| Button column 1 | PC12 | 2 |
| Button column 2 | PC9 | 6 |
| Button column 3 | PC7 | 9 |
| Button column 4 | PC1 | 12 |
| Button column 5 | PB14 | 15 |
| Shared I2C SDA | PB12 | 26 |
| Shared I2C SCL | PB11 | 27 |
| 3.3 V | 3V3 | 36 |
| Ground | GND | 3 |

Display CS2 remains disconnected. DRV2605L address is 0x5A; MPU6050 AD0 is tied low for 0x68. Preserve exclusive display ownership and one button scanner.

Native audio is retired from the product. PB13 and PC8/PC10/PC11 may still be physically wired to experimental amplifiers; do not drive or reassign them without checking the actual assembly. Never ground bridge-tied speaker outputs or join amplifier outputs.

Power off before wiring changes. Verify shorts, 3.3 V supply headroom and I2C pull-ups; do not connect 5 V to the active peripheral bus. This is a documented mapping, not a new electrical qualification.
