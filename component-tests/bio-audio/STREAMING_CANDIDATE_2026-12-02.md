# BIO I2S streaming candidate — engineering record

Date: 2026-12-02
Branch: `bio-i2s-streaming-candidate-2026-12-02`
Status: experimental; **not hardware-qualified**

## Executive summary

The proposed replacement BIO kernel is a streaming serializer for the current Xous FIFO1 contract:

```text
frame_count
left_sample_0
right_sample_0
left_sample_1
right_sample_1
...
```

The 188-byte executable `bio_code!` payload has been run through the local instruction-level RV32IMC/BIO test suite. The rerun on 2026-12-02 produced **50/50 passing cases**. The longest case consumed 95,942 stereo frames (two seconds at 47,971 frames/s), reconstructed all transmitted sample bits, and reported every BCLK half-edge interval as 113–114 modelled core cycles, including frame boundaries.

This is a model-level result only. It is **not** a Verilator RTL simulation, an Xous target build, an oscilloscope capture, or proof of audible output. Do not flash the candidate yet.

## Why the previous candidate was rejected

The earlier phase-balanced implementation generated a table of GPIO states for each frame. Its within-frame edge cadence was stable, but it introduced a 2,735-cycle inter-frame gap (about 3.9 microseconds at the modelled 700 MHz BIO execution clock). That violates the desired continuous stream timing. It is retained in the earlier research notes for comparison, not recommended for playback.

## Current streaming design

The new C reference implementation computes each DIN bit in the per-bit loop, independent of whether the bit value is zero or one:

1. Read the left and right 16-bit sample words from BIO FIFO1 before emitting the frame.
2. Set LRCLK and DIN while BCLK is low.
3. Wait one BIO quantum.
4. Raise BCLK, wait one BIO quantum, then lower BCLK.
5. Repeat for 32 BCLK periods per channel slot.
6. After all frames, leave BCLK and DIN low, set LRCLK high, and send completion token `0xA0D10C01` through FIFO2.

Each 32-BCLK channel slot contains one I²S delay bit, 16 MSB-first sample bits, and 15 zero-padding bits. The two channel slots make 64 BCLK periods per stereo frame. The Xous-side FIFO producer remains unchanged.

## Local test results

The 50 cases comprise:

| Test group | Cases | Result |
|---|---:|---|
| Zero, one, alternating, walking-one, walking-zero and PRBS patterns | 40 | PASS |
| Explicit left/right channel separation patterns | 4 | PASS |
| Chunked 40-frame stereo stream | 1 | PASS |
| 110-frame 440 Hz stream | 1 | PASS |
| 95,942-frame / two-second Xous-format stream | 1 | PASS |
| Invalid frame counts (0 and 120,001) | 2 | PASS |
| FIFO starvation, host refill and resume | 1 | PASS |
| **Total** | **50** | **50 PASS / 0 FAIL** |

The C++ RV32IMC/BIO model ran 49 cases. A separate Python RV32IMC/BIO model ran the FIFO starvation/refill case. Both model BIO special-register behaviour; neither is the Baochip Verilator gate-level RTL model.

### Two-second case

- Sample rate in the generated stream: 47,971 frames/s.
- Stereo frame count: 95,942.
- BCLK rising edges: 6,140,288.
- BCLK transitions: 12,280,576.
- FIFO1 words consumed: 191,885 (one frame count plus two words per frame).
- Modelled RV32 instructions executed: 71,764,643.
- Sample/DIN/LRCLK mismatches: 0.
- BCLK half-edge interval: 113–114 modelled core cycles, including frame boundaries.
- Completion token: `0xA0D10C01`.
- Candidate payload SHA-256: `bb7ce65686423efa951457368e0bda5a50f43a57f4d973f23054d077c587360f`.

The test harness was rerun from the committed candidate bundle and printed `SUMMARY 50 / 50`.

## Hardware and SDK research

### BIO route

The Dabao public header pinout exposes the currently used BIO route:

| Signal | Dabao chip pin | BIO index |
|---|---|---:|
| DIN | PC8 | 24 |
| LRCLK / WS | PC10 | 26 |
| BCLK | PC11 | 27 |

These are real Dabao header positions. Keep this route for the next candidate test; do not move wires to arbitrary pins.

Sources:
- [Dabao pinout CSV](https://github.com/baochip/dabao/blob/main/docs/pinout/pins.csv)
- [Baochip BIO RTL](https://github.com/baochip/baochip-1x/blob/main/rtl/modules/bio_bdma/rtl/bio_bdma.sv)
- [Xous BIO API](https://github.com/betrusted-io/xous-core/tree/main/libs/bao1x-api/src)

The special-register clear-mask discussion was reviewed against the BIO RTL. The existing `x23` clear masks were consistent with clear-on-zero semantics; they were not established as the audio failure.

### Daric SDK portability

The Daric SDK provides useful hardware-level reference code. Its BIO register addresses, BIO core/IMEM model and PB/PC-to-BIO pin mapping align with Baochip/Xous definitions. The BIO HAL is useful as a comparison for low-level setup.

It is not a drop-in Xous application/runtime replacement. Its startup code, BSP, clocks, interrupt integration and board setup remain platform-specific.

Sources:
- [Daric BIO register definitions](https://github.com/crossbar-inc/daric-sdk/blob/main/drivers/Inc/daric_bio.h)
- [Daric BIO HAL](https://github.com/crossbar-inc/daric-sdk/blob/main/drivers/Src/daric_hal_bio.c)
- [Daric pin map](https://github.com/crossbar-inc/daric-sdk/blob/main/drivers/Inc/daric_hal_pinmap.h)

### Dedicated UDMA I2S

The Baochip RTL contains a genuine DMA-fed I2S master peripheral:
- TX DMA registers begin at `0x5010e010`.
- TX size/configuration are at `0x5010e014` and `0x5010e018`.
- Master clock/word-select/data setup is in the I2S master register block.
- The serializer consumes data from a TX FIFO and emits serial data using its hardware state machine.

The master alternate-function signals are:
- PD10 / AF1: I2S master SD.
- PD11 / AF1: I2S master WS/LRCLK.
- PD12 / AF1: I2S master SCK/BCLK.

The public Dabao 40-pin header CSV does not list PD10/PD11/PD12. Their presence in silicon RTL does not mean they are available on the standard header. A schematic/test-point route must be confirmed before considering UDMA as a replacement for the wired BIO route.

Sources:
- [UDMA I2S register interface](https://github.com/baochip/baochip-1x/blob/main/rtl/ips/udma/udma_i2s/rtl/udma_i2s_reg_if.sv)
- [UDMA I2S TX channel](https://github.com/baochip/baochip-1x/blob/main/rtl/ips/udma/udma_i2s/rtl/i2s_tx_channel.sv)
- [UDMA I2S clock/WS generator](https://github.com/baochip/baochip-1x/blob/main/rtl/ips/udma/udma_i2s/rtl/i2s_clkws_gen.sv)
- [SoC peripheral and pin interface](https://github.com/baochip/baochip-1x/blob/main/rtl/modules/ifsub/rtl/ifsub1_intf.sv)

## MAX98357A interface

The MAX98357A accepts standard I²S. Its DIN, BCLK and LRCLK inputs must be checked at the amplifier pins. A FIFO completion token cannot prove that the physical pins toggled or that the amplifier is powered/enabled.

Manufacturer source: [MAX98357A/MAX98357B datasheet](https://www.analog.com/media/en/technical-documentation/data-sheets/MAX98357A-MAX98357B.pdf).

## Known limitations and next gates

1. **Build integration:** compile this exact module through the actual Xous `bio_code!` macro in the user's complete `xous-recovery` checkout. Compare the resulting BIO payload to the documented SHA-256 and byte sequence, allowing only macro alignment padding.
2. **Full RTL simulation:** run against the Baochip Verilator model once its complete build inputs/model are available. The current 50-case test is instruction-level, not gate-level.
3. **Electrical verification:** only after build and RTL gates, capture DIN/BCLK/LRCLK at the MAX98357A inputs. Confirm power, SD_MODE and common ground.
4. **Hardware playback:** produce one firmware image only after the earlier gates pass. Do not reflash merely to vary amplitude.

No device image was flashed as part of this work.
