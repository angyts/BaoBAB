# BIO-backed e-paper SPI performance experiment

**Status:** experimental branch `perf/bio-epaper-spi`; target build and physical qualification pending.

## Why

The known-good Rust GPIO transport drives PC2/SDA and PC0/SCK with separate IOX IPC operations. The physical Rust test measured approximately 4.3 seconds for a full 4,000-byte region and 794ms for a 384-byte region. The MicroPython baseline uses native SoftSPI at 500kHz: a 4,000-byte transfer took about 103ms, while a small 144-byte transfer took about 5ms.

The controller's measured FC BUSY interval is approximately 361.5ms. Therefore, the same FC waveform cannot deliver 300ms end-to-end: BUSY alone exceeds 300ms. The realistic same-waveform target is about 367ms for a small region and 465ms for a full 4,000-byte plane, before any extra software overhead.

## Design

The BIO engine shifts the SPI bits locally. The Xous process feeds bytes into a hardware FIFO; it does not make an IOX IPC call for every SCK edge.

```text
Rust / Xous
    |
    | TX FIFO1: CS control + 0x100|byte
    v
BIO core (local RISC-V program)
    |  PC2 / BIO18 = SDA
    |  PC0 / BIO16 = SCK
    |  PC3 / BIO19 = CS
    |  1MHz output quantum, 2 quanta/bit => 500kHz target SCK
    v
E-paper controller

BIO core -- FIFO2 completion token --> Rust / Xous

PB2/DC, PB3/RESET, PB4/BUSY remain IOX GPIO.
```

The default backend remains the physically proven GPIO driver. BIO is selected explicitly with `app test bio`; `app test gpio` restores the fallback. BIO construction or qualification failure attempts to restore GPIO automatically.

## FIFO protocol

- FIFO1 is eight words deep. The host checks its level before every write; never stream 4,000 words without backpressure.
- A word of the form `0x100 | byte` is a data byte, including a zero byte.
- Control word 0 asserts CS.
- Control word 1 releases CS and returns a completion token in FIFO2.
- Control word 2 drains all previously queued bytes and returns a completion token without releasing CS. This is essential for the register-read sequence.

## Bidirectional SDA readback

For register reads, the BIO core must finish shifting the command before PC2 changes direction:

1. Assert CS and queue the register command through BIO.
2. Send control word 2 and wait for the FIFO2 drain token.
3. Deinitialize the BIO core and unmap only PC0/PC2/PC3.
4. Preload GPIO latches so CS and SCK remain low; configure PC2 as input.
5. Sample SDA while SCK is high.
6. Release CS, restore safe GPIO latches, reload the BIO program, remap the pins and send the four bootstrap words.

The IOX mux is shared. In this pinned HAL, `IoConfigMode::ClearOnly` complements the supplied mask. `unmap_our_bio_pins()` uses `!BIO_PIN_MASK` to clear only PC0/PC2/PC3, clears only this driver's DATA/CS sync-bypass bits, and preserves other shared inversion/bypass settings. Do not simplify this helper.

## Explicit qualification

`app test bio` currently runs the write-only laboratory path:
1. Replaces the GPIO transport with BIO, retaining the prior normal-refresh timestamp.
2. Claims one BIO core, FIFO1/FIFO2 and BIO pins 16/18/19.
3. Initializes the controller and presents a D7 full-frame base.
4. Runs 100 FC regional partial updates with a bounded experimental budget; normal applications retain the five-update policy.
5. Reports wall-clock sustained FPS and maximum individual presentation FPS, then leaves a D7 FPS result screen visible.

Hybrid RAM readback is deliberately excluded from this first BIO write qualification. The BIO-to-GPIO SDA direction transition and CS continuity still need a separate hardware test. Do not describe RAM readback as qualified by this benchmark.

`app test gpio` switches back to the known-good GPIO backend.

The BIO backend is not the default until the pinned Xous target build succeeds and the physical test confirms correct pixels, RAM readback, BUSY handling, no ghosting/regressions, and measured transfer/refresh timings. Keep the target SCK at 500kHz until qualified; do not increase the clock speculatively.

## Timing to record

- Actual BIO quantum frequency and derived SCK.
- FIFO queue time for command and data payloads.
- CS transaction completion time (BIO byte shifting).
- BUSY assertion and release durations.
- End-to-end C7/FC presentation time.
- RAM readback time separately from write/refresh timing.

Do not report theoretical bit-clock FPS as panel FPS. The walking-bird benchmark measures end-to-end display presentation latency.


## First 100-frame FC laboratory run (2026-12-06)

On the pinned Baochip candidate, the user visually confirmed the BIO bird benchmark and result screen. The 100-frame FC laboratory run reported `present_ms=47099`, `wall_ms=47119`, sustained `2.12 FPS`, and maximum presentation `2.14 FPS`. The first 100-frame renderer reused a four-pose/four-position pattern every four frames, so repeated-looking cycles were expected; the subsequent main-branch change makes all 100 frames distinct and adds a host regression test. The next hardware run must verify this new visual sequence. This is a software-measured rate and human-confirmed display output, not a 3 FPS qualification. The measured FC BUSY interval remains about 361 ms, which alone exceeds the 333 ms budget required for 3 FPS.


## Second physical 100-frame BIO FC run (2026-12-06)

Candidate source revision: `5fda7d5bdb9906665a6519a21d7085c6c9397f0e`. User visually confirmed the 100-distinct-frame animation looked correct. Device log: `present_ms=42014`, `wall_ms=42034`, sustained `2.37 FPS`, maximum individual presentation `2.39 FPS`; final status `PASS`, BIO backend retained. FC BUSY release measured 357 ms on every observed frame. The first frame included a large 3,840-byte FC region; subsequent bird motion used a 156-byte region, consistent with the moving object crossing the landscape axis. This is a 0.25 FPS improvement over the previous 2.12 FPS run, but remains below 3 FPS.

The same log shows the full-screen D7 base refresh took 1,891 ms after controller initialization (BUSY release about 1,711 ms). The prior MicroPython qualification records C7 full-frame activation around 1,720 ms, so C7 is not a promising route to 3 FPS for this panel based on available measurements. Keep FC for the moving-region benchmark. Do not infer that C7 has been tested in the Rust BIO 100-frame path.


## Third optimization iteration (source-only, 2026-12-06)

Two host-side overhead reductions are staged for the next target/physical qualification:

- `BioSpiIo::wait_busy_level` continues sampling PB4 every 1ms, but checks the Ticktimer deadline every eight samples rather than every sample. This reduces Ticktimer IPC during the approximately 357ms FC BUSY interval while retaining observed BUSY assertion/release and a finite deadline. Deadline detection may overshoot by at most seven polling intervals (plus scheduler delay); the next physical run must verify no meaningful latency regression.
- Per-region, FC activation and post-activation rewrite diagnostics in `epaper.rs` are now Trace-only. With `debug-boot`, the default log level is Debug, so these per-frame messages previously generated logging traffic on every refresh. Trace output remains available when explicitly enabled.

PB2/DC remains on IOX. The repository's source audit documents contradictory PB BIO mapping helpers in pinned Xous `bcfdca404`; do not attempt BIO control of PB2 until resolved against RTL and physical readback. No SPI clock, waveform, BUSY polarity, or refresh budget was changed. These source changes have not yet been target-built or measured on hardware.


## Third physical 100-frame FC laboratory run (2026-12-06)

Candidate BaoBAB revision: `6d21f82b3114484193f76b2717a4d287a67292e4`; pinned Xous `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. The user confirmed the 100-frame animation looked correct. Device log: `present_ms=40918`, `wall_ms=40938`, sustained `2.44 FPS`, maximum individual presentation `2.45 FPS`; final BIO test status PASS. Compared with the preceding 2.37 FPS run, this is +0.07 FPS (about 3%). This candidate included reduced Ticktimer deadline IPC during PB4 polling and Trace-level FC region/activation logging. It did **not** yet demote the per-wait PB4 entry message: the uploaded log still contains hundreds of `DBG [WELCOME-BUSY] wait PB4=...` records. Commit `db81308` demotes that remaining per-wait message to Trace; this is a source-only follow-up, not part of the just-tested image.

The test's 100 FC refreshes completed and the user visually confirmed the animation. The result remains write-only BIO qualification; it does not qualify BIO RAM readback, resource teardown, or 3 FPS. Preserve 500kHz and the FC sequence.
