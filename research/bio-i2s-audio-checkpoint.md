# Baochip BIO I2S audio — recovery checkpoint

## Status (2026-12-03)

Local checkout `xous-recovery`, detached at `bcfdca404` (v0.10.1). Goal: native BIO I2S playback through MAX98357A on BaoBAB/Dabao. PWM fallback abandoned; no UART debugging or boot0 changes. This is a research checkpoint, not a claim of working audio.

## Wiring and architecture

| Signal | Pad | BIO bit |
|---|---|---|
| DIN | PC8 | 24 |
| LRCLK | PC10 | 26 |
| BCLK | PC11 | 27 |

These are the current software assignments; physical signal quality and routing still require verification. PIN_MASK = 0x0D000000. Host generates 440 Hz mono PCM duplicated to stereo, 16-bit samples in 32-bit slots. Target quantum 6,144,000 Hz, nominal BCLK 3,072,000 Hz and LRCLK 48,000 Hz, assuming two quanta per bit and 64 bits per frame. Actual timing is not measured. Tone duration 250 ms, 10 ms fades, default peak 512, maximum 4096.

```mermaid
flowchart LR
 A[Console audiosuite bio-i2s] --> B[Rust I2sTone wrapper]
 B --> C[FIFO1 frame count and PCM]
 C --> D[BIO kernel]
 D --> E[PC8 PC10 PC11]
 E --> F[MAX98357A]
 F --> G[Speaker]
 D --> H[FIFO2 completion]
 H --> B
```

## Local files

- `libs/bio-lib/src/i2s_audio.rs`: resource claim, core initialization, FIFO handles, bounded writes and completion wait, tone synthesis and cleanup.
- `libs/bio-lib/src/i2s_audio_kernel.rs`: assembly via `bio_code!`, symbols `I2S_AUDIO_START` and `I2S_AUDIO_END`.
- `libs/bio-lib/src/i2s_clock.rs`, `i2s_clock_kernel.rs`, `i2s_line_hold.rs`, `i2s_line_hold_kernel.rs`, `i2s_pin_audit.rs`, `i2s_pin_audit_kernel.rs`: diagnostic implementations present locally; contents not fully reviewed in continuation.
- `apps-dabao/dabao-console/src/cmds/audiosuite.rs`, `i2s_clock.rs`: console commands; registered in `cmds.rs`.
- `libs/bio-lib/src/lib.rs`: module registration.

## BIO special registers and suspected compiler ABI defect

Reference: [BIO register documentation](https://github.com/betrusted-io/xous-core/blob/v0.10.1/libs/bio-lib/src/lib.rs).

| Register | ABI alias | BIO purpose |
|---|---|---|
| x17 | a7 | FIFO1 |
| x18 | s2 | FIFO2 |
| x20 | s4 | quantum wait on write |
| x21 | s5 | GPIO data |
| x24 | s8 | output enable set |
| x26 | s10 | GPIO mask |
| x31 | t6 | core ID/time |

FIFO reads stall on underflow. The generated kernel included an ordinary callee-save prologue, despite using special BIO registers. In particular `sw s2, 28(sp)` can read empty FIFO2 before playback starts. This is a plausible hardware stall, not yet experimentally confirmed. Ordinary RV32IMC simulation may not model these side effects. The kernel never returns, so these saves are unnecessary. Applied and verified local diff:

```diff
 BIO_AUDIO_MAIN:
-    addi sp, sp, -32
-    sw s2, 28(sp)
-    sw s4, 24(sp)
-    sw s5, 20(sp)
-    sw s8, 16(sp)
-    sw s10, 12(sp)
```

Backup: `libs/bio-lib/src/i2s_audio_kernel.rs.before-prologue-fix-20261203-061633`. Wrapper unchanged. Future compiler-generated kernels must audit final disassembly for all special registers, including implicit ABI saves, and avoid unintended memory accesses. The initial `lui sp, 1` and call remain; their necessity can be reviewed separately.

## Important correction: ClearOnly mask semantics

Do NOT change `clear.mapped = !PIN_MASK` or `io.mapped = !PIN_MASK` in this release. Although generic BIO config documentation suggests a clear mask, the actual [IOX implementation](https://github.com/betrusted-io/xous-core/blob/v0.10.1/libs/bao1x-hal/src/iox.rs) inverts the enable bit in ClearOnly mode, then clears PIOSEL for selected pins. Thus the complemented mask is correct for `mapped`. Other fields in [BIO hardware setup](https://github.com/betrusted-io/xous-core/blob/v0.10.1/libs/bao1x-hal/src/bio_hw.rs) use conventional AND-NOT semantics. Do not conflate them. An earlier proposed change was wrong and the guarded script aborted before writing: five `clear.mapped` occurrences and one `io.mapped` occurrence. Preserving the mask avoids disconnecting unrelated BIO routes.

## ELF extraction and loader

[Upstream bio_code macro](https://github.com/betrusted-io/xous-core/blob/v0.10.1/libs/bao1x-api/src/bio.rs) embeds a four-byte `.word .` header at the start symbol. It returns bytes after that header through the end symbol, with `None` padding. The header is not an instruction. `bio_code_aligned!` instead supplies a NOP pad word. [Host BIO API](https://github.com/betrusted-io/xous-core/blob/v0.10.1/libs/bao1x-hal/src/bio.rs) passes bytes to the service; hardware loader copies little-endian words into the selected core's instruction memory. No separate binary is needed for normal runtime loading. Offline extraction is useful for disassembly and simulation: locate ELF section containing both symbols, translate symbol VMA to file offset using section address and offset, skip four bytes, extract end-start-4 bytes, validate bounds and compare against final disassembly. Do not assume an old payload matches a rebuilt ELF.

## Evidence and limitations

- Earlier hardware tone reportedly completed but was inaudible; FIFO completion is not an audible PASS.
- Current generated kernel was described as independently simulated before the patch; exact simulator sources/results are not included in this checkpoint. Repeat simulation on the new linked payload, including BIO FIFO/GPIO/quantum semantics rather than ordinary CPU behavior alone.
- Latest build log reports successful packaging and signing: kernel 1,172,224 bytes, 2,211,840 bytes free; loader.uf2 and xous.uf2 generated. The log tail does not independently establish that the modified dabao-console ELF was rebuilt or installed. Check the application artifact and symbols before flashing. No post-patch hardware test yet.
- Local untracked source and backups are not committed by this documentation commit.

## Resume checklist

1. Locate freshly built dabao-console ELF; verify timestamps, symbols and actual application packaging. Inspect build log with `grep -a` if it contains binary bytes.
2. Extract the linked BIO payload and disassemble; confirm removed stack stores are absent and no unintended special-register accesses remain.
3. Repeat simulation with FIFO1 input and initially empty FIFO2; check exact completion token, sample count, bit order, I2S one-bit delay, LRCLK/BCLK edge timing, channel boundaries and FIFO starvation. The current blocking FIFO reads may stretch clocks if the host cannot keep up; investigate rather than assume continuous I2S.
4. Verify completion token value rather than merely FIFO2 nonempty; consider stale FIFO contents and resource cleanup on errors.
5. Verify physical BCLK/LRCLK/DIN at amplifier, supply, common ground and shutdown/channel selection. Test at low amplitude with speaker correctly connected across amplifier outputs, not GPIO or ground.
6. Deploy only the intended application using the established recovery workflow; do not flash boot0 or unrelated boot components. Run `audiosuite bio-i2s`, record result and audible outcome separately.
7. If silent, isolate clock waveform, PCM data and amplifier behavior before introducing new backends.
