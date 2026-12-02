# Xous ELF BIO payload verification — 2026-12-02

Status: **instruction-level model pass for the exact no-relax payload reproduced from the Xous ELF**.
Not a Verilator RTL or physical hardware qualification.

## User's Xous build evidence

ELF:
`target/riscv32imac-unknown-xous-elf/release/dabao-console`

BIO linker symbols:

| Symbol | Address | Offset from `I2S_AUDIO_START` |
|---|---:|---:|
| `I2S_AUDIO_START` | `0x26030` | `0x00` |
| `BIO_AUDIO_HALT` | `0x26040` | `0x10` |
| `BIO_AUDIO_MAIN` | `0x26042` | `0x12` |
| `BIO_AUDIO_BB2` | `0x26070` | `0x40` |
| `BIO_AUDIO_BB3` | `0x26074` | `0x44` |
| `BIO_AUDIO_BB4` | `0x26084` | `0x54` |
| `BIO_AUDIO_BB5` | `0x26092` | `0x62` |
| `BIO_AUDIO_BB7` | `0x260b8` | `0x88` |
| `BIO_AUDIO_BB10` | `0x260ea` | `0xba` |
| `I2S_AUDIO_END` | `0x260f0` | `0xc0` |

The macro region is 192 bytes total. Its first four bytes are the loading-offset header, leaving a 188-byte executable payload.

User-extracted header: `30 60 02 00`.
User-extracted executable payload SHA-256:
`7fb689123500be260df620b14b9d458c637a79a7af5f27d48413ced135c51116`.

## Cause of the original byte mismatch

The separately assembled reference payload used linker relaxation for:

```asm
call BIO_AUDIO_MAIN
```

That became a 2-byte compressed `C.JAL` instruction (`11 20`).

The actual Xous ELF retains the non-relaxed 8-byte call sequence:

```asm
auipc ra, 0
jalr 10(ra)
```

Bytes: `97 00 00 00 e7 80 a0 00`.

This moves the following code by six bytes and changes branch offsets, so a raw whole-payload comparison reports many different byte positions. It does not, by itself, establish a functional difference in the transmitter loops.

## Reproduction

Using the candidate archive's `macro_equiv.S` and `macro_equiv.ld`:

```sh
clang --target=riscv32-unknown-elf -march=rv32imac -mabi=ilp32 \
  -c macro_equiv.S -o macro_equiv.o
ld.lld -m elf32lriscv --no-relax -T macro_equiv.ld \
  -o macro_equiv_norelax.elf macro_equiv.o
```

Extracting the 188-byte region after the four-byte header produced:

`7fb689123500be260df620b14b9d458c637a79a7af5f27d48413ced135c51116`

This is an exact SHA-256 match to the payload extracted by the user from the actual Xous ELF. The no-relax build's BIO symbol offsets also match the user's ELF symbol offsets listed above.

## Tests against the no-relax payload

The local RV32IMC/BIO instruction-level suite was rerun after replacing the reference image with the newly built no-relax 188-byte payload:

- Primary suite: **50/50 passed**.
- Two-second stream: 6,140,288 BCLK rising edges, 113–114 modelled core cycles per half-edge.
- Separate `run_starvation.py`: **1/1 passed**.
- No reconstructed sample or LRCLK mismatches.

The simulation used the same 188-byte no-relax executable image whose SHA-256 matches the user's Xous ELF extraction.

## Qualification boundary

Established:
- The BIO payload is present in the built Xous ELF.
- Region size and BIO symbol offsets match a no-relax assembly of the candidate source.
- The no-relax 188-byte payload passes the supplied instruction-level suite.

Not established:
- Full Baochip Verilator RTL simulation.
- Physical waveforms at PC8/PC10/PC11.
- MAX98357A power/SD_MODE and signal integrity.
- Audible hardware playback.

**Do not flash solely on this result.** The next gate is Baochip RTL simulation and then controlled electrical verification.
