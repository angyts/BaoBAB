# BaoBAB nine-button controller

Validated on Dabao, Xous bcfdca404, 2026-12-04. Passive 2×5 matrix, nine switches, seven GPIOs; no expander, supply or direct ground connection.

| Signal | GPIO | Header pin | Wire | Controls |
|---|---|---|---|---|
| R1 | PB5 | 35 | Blue | Joystick common |
| R2 | PB1 | 29 | Blue | Four pushbutton common |
| C1 | PC12 | 2 | Green | Right / UpperLeft |
| C2 | PC9 | 6 | Green | Down / UpperRight |
| C3 | PC7 | 9 | Green | Up / LowerLeft |
| C4 | PC1 | 12 | Green | Select / LowerRight |
| C5 | PB14 | 15 | Green | Left only |

Keep commons separate. R2C5 is absent. Bit positions in row-major order: Right 0, Down 1, Up 2, Select 3, Left 4, UpperLeft 5, UpperRight 6, LowerLeft 7, LowerRight 8.

## Tested implementation
Local Xous files: apps-dabao/dabao-console/src/cmds/buttons.rs and buttons/driver.rs. Register ButtonsCmd in cmds.rs. Driver initializes rows as inputs, sets output latches low, prepares column direction before switching mux to GPIO, enables column pull-ups. Scan one row low at a time, other high impedance; settle 1 ms, read PB and PC banks, release row. Console sleeps 3 ms between scans (actual period includes IPC overhead). Whole-matrix debounce 20 ms. Ambiguous if R2C5 appears or two or more shared active columns form a rectangle. Drop releases pins to GPIO inputs without pull-ups; does not restore UART or display ownership. Commands: buttons read, buttons watch, buttons raw (30-second bounded diagnostics).

## Hardware results
First four-column test detected eight contacts. Full five-column driver compiled, flashed and detected all nine individually, one press each, 19 raw changes, zero ambiguous samples. Lower-right requires firmer pressure; raw test reported 19 accepted presses, 43 raw changes, zero ambiguous samples. Two extra raw closures were filtered; mechanical switch/contact or solder joint suspected, not proven.
Combination test: 56 raw changes, 0 ambiguous samples, 29 accepted presses. Observed masks: 024 Up+UpperLeft, 041 Right+UpperRight, 021 Right+UpperLeft (same column), 110 Left+LowerRight, 090 Left+LowerLeft, 120 UpperLeft+LowerRight, 0C0 UpperRight+LowerLeft, 150 Left+UpperRight+LowerRight, 190 Left+LowerLeft+LowerRight, 044 Up+UpperRight. Deliberate ghosting rejection and exhaustive combinations not tested.

## Boot and integration constraints
Boot0 is immutable and must not be changed. Boot0 debug.rs configures PB14 AF1 UART TX; Boot1 and loader also initialize console. USB is separate. GPIO OE does not override alternate-function OE: see iomtx in https://github.com/baochip/baochip-1x/blob/main/rtl/modules/ifsub/rtl/iox.sv . GPIO pull-up RTL explicitly uses IV=ffff despite SVD reset value zero. Runtime handover prepares GPIO OE before selecting GPIO. Cold/warm reset safety for all held combinations is not established. Prototype decision: existing wiring without series resistor; keep buttons released during startup; disconnect matrix for recovery if needed. Opposing driven outputs could cause contention even at 3.3 V. No intentional electrical destruction or zeroization mechanism implied. PC1 is MOSI in existing native soft-SPI display code: do not run that driver concurrently; resolve pin ownership before integration. PB1 is now matrix row, not PWM; possible future BIO PWM on former I2S pins PC8/10/11, not validated. Preserve USB PC13 and leave PB13 disconnected.

## Build and flash
From local xous-core (preserve existing modifications):
```sh
export BAOBAB_CC="$HOME/Documents/Code/dabao-sdk/xpack-riscv-none-elf-gcc-15.2.0-1/bin/riscv-none-elf-gcc"
cargo xtask dabao dabao-console
```
Use documented serial UF2 procedure in https://github.com/angyts/getting-started-baochip#flashing-a-rebuilt-dabao-xous-firmware ; loader, xous, apps individually, verify each transfer. No Boot0/Boot1 update.

## Remaining work
Archive exact local tested source and installer; this document is the test ledger, not a source snapshot. Add exclusive GPIO ownership, per-key debounce if needed, fail-closed ambiguous-state handling with release-to-rearm for wallet approval, and explicit startup validation. No production wallet approval should use raw samples.
