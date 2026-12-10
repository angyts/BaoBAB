# BIO-backed e-paper SPI performance experiment

> **Current checkpoint — 10 December 2026:** Current Ethereum driver claims six pins (mask 0x000d001c), FIFO1/2; observed Core1. Full refresh ~2.2 s, each 4001-byte read 574 ms, cleanup ~7.74 s. PB mapping discrepancy resolved in ce9a96e16 (#1018). Historical GPIO handoff/readback descriptions below no longer describe Ethereum runtime. Welcome integration not independently retested. See [10 December wallet/BIO checkpoint](../research/WALLET_BIO_CHECKPOINT_2026-12-10.md) for evidence, current allocation and next UAT. Historical sections below are retained for provenance where applicable.

**Status (10 December):** Ethereum experimental BIO-only runtime signalling and bidirectional RAM readback passed two non-secret cleanup runs. Earlier write-only Welcome benchmarks below are historical. Production qualification remains open.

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

The Welcome boot default remains the physically qualified GPIO/IOX backend, matching candidate `e1da675`. BIO was physically benchmarked only after the explicit GPIO-to-BIO handoff via `app test bio`; the 100-frame FC run reached 2.46 FPS with visible output and final PASS. This does not establish direct BIO boot or production qualification: controller RAM readback, complete lifecycle/failure cleanup, HAL-enforced pin lease and long-duration electrical/endurance qualification remain outstanding.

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

PB2/DC remains on IOX. The repository's source audit documents contradictory PB BIO mapping helpers in pinned Xous `bcfdca404`; do not attempt BIO control of PB2 until resolved against RTL and physical readback. No SPI clock, waveform, BUSY polarity, or refresh budget was changed. These changes were target-built and physically tested in the subsequent candidate: the 2.44 FPS run still included the per-wait Debug entry message; the follow-up `db81308` removed that remaining log flood and the final 2.46 FPS run confirmed the combined result.


## Third physical 100-frame FC laboratory run (2026-12-06; before final log fix)

Candidate BaoBAB revision: `6d21f82b3114484193f76b2717a4d287a67292e4`; pinned Xous `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. The user confirmed the 100-frame animation looked correct. Device log: `present_ms=40918`, `wall_ms=40938`, sustained `2.44 FPS`, maximum individual presentation `2.45 FPS`; final BIO test status PASS. Compared with the preceding 2.37 FPS run, this is +0.07 FPS (about 3%). This candidate included reduced Ticktimer deadline IPC during PB4 polling and Trace-level FC region/activation logging. It did **not** yet demote the per-wait PB4 entry message: the uploaded log still contains hundreds of `DBG [WELCOME-BUSY] wait PB4=...` records. Commit `db81308` demotes that remaining per-wait message to Trace; this is a source-only follow-up, not part of the just-tested image.

The test's 100 FC refreshes completed and the user visually confirmed the animation. The result remains write-only BIO qualification; it does not qualify BIO RAM readback, resource teardown, or 3 FPS. Preserve 500kHz and the FC sequence.


## Final BIO write-path iteration (2026-12-06)

Candidate source revision: `e1da6751c56db251e7c62ea7f85f55aaafa8ea02`; pinned Xous `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. The clean combined build passed 104 host tests, target compilation and detached-app packaging. Both `dabao-console` and `baobab-welcome-device` were present; candidate ELF and all three UF2 checksums passed; the known-good loader comparison was identical. Only `apps.uf2` was flashed. User confirmed the 100-frame display looked correct.

Device result: `present_ms=40622`, `wall_ms=40642`, sustained `2.46 FPS`, maximum presentation `2.46 FPS`; BIO test returned PASS and retained the BIO backend. The run showed no per-wait PB4 Debug log flood after commit `db81308`. The repeated 100-frame FC benchmark is now considered the final performance experiment for this screen-driver workstream. It did not reach 3 FPS.

### Interpretation and hard limit

3 FPS requires at most 333.3ms per frame. The measured FC BUSY release interval is approximately 357–362ms, before transfer, post-activation 0x24 rewrite, rendering, IPC and settling. Thus 3 FPS cannot be reached by optimizing host software while retaining this FC waveform and current panel behavior. The current 2.46 FPS is close to the same-waveform ceiling; do not claim 3 FPS. Reaching it requires a separately documented and physically qualified faster panel waveform or a different display/controller, not simply removing the software refresh budget or skipping BUSY.

### Evidence boundaries

- Physical evidence: user visually confirmed the 100-frame animation/result on the panel for the final run; device log reports PASS, 2.46 FPS average and maximum.
- Software evidence: 104 portable tests passed; target combined build and detached-app package checks passed.
- Not established by this final BIO run: BIO RAM readback, full BIO teardown/reacquisition under all failure paths, logic-analyzer timing/electrical margins, long-duration ghosting/endurance, panel temperature dependence, recovery from actual ghosting, or production-safe shared pin ownership.
- The 100-update laboratory mode is explicitly opt-in and bounded. Normal DisplayService policy remains five consecutive partial updates before a normal full refresh; the normal 180-second F7 cooldown is unchanged. Do not silently move the lab budget into normal UI policy.
- The BIO driver remains explicitly selected by the lab command. Do not make it the default merely because the write-only animation passes.

## Future research and test backlog

These are proposals, not completed work. Keep each item explicitly labelled until source audit, tests and physical evidence exist.

1. **BIO bidirectional RAM readback:** implement a separate bounded test for PC2 output-to-input turnaround; drain FIFO with control token, preserve CS continuity, sample SDA while SCK high before falling edge, account for the controller's 0x27 dummy byte and 0x41 plane selector, test both 0x24/0x26 planes with known patterns, restore the framebuffer and verify it visually. The MicroPython readback success does not qualify the BIO implementation.
2. **Resource lifecycle and fault injection:** test FIFO handles released before BIO resource lease; pin unmapping on every error; BIO core stop/deinit; constructor partial-failure cleanup; repeated BIO-to-GPIO-to-BIO switching; unexpected FIFO token; full FIFO timeout; BUSY assertion/release timeout; process termination and recovery. Preserve ownership if shutdown fails; do not allow a second owner to drive pins concurrently.
3. **Authoritative pin lease:** integrate display pin ownership at the HAL authority, not just an application convention. Validate sender identity from the kernel message envelope. Guard ConfigureIox, SetGpioBank by mask intersection, GetGpioBank, IRQ registration and ConfigureBio. The pure policy model in `apps/welcome/src/pin_lease.rs` is not enforcement until every HAL path uses it.
4. **BUSY interrupt experiment:** inspect the pinned HAL IOX IRQ registration and notification path, IRQ ownership, pending-bit acknowledgement, event loss behavior, and context lifetime. Keep ISR short and nonblocking; use a finite deadline and require observed BUSY assertion then release. Compare against current 1ms IOX polling. Do not add a second IRQ owner or change the pin without a source-backed review.
5. **PB-to-BIO mapping resolution:** inspect the exact pinned `bcfdca404` HAL helpers, generated SVD and Baochip RTL. Existing PB mapping helpers disagree. Do not move PB2/DC, PB3/RESET or PB4/BUSY to BIO until the mapping is reconciled and verified by independent pin-level measurement.
6. **Waveform/3 FPS research:** obtain exact panel revision and manufacturer-supported waveform/LUT documentation; measure FC BUSY under controlled temperature and supply conditions. A candidate waveform must preserve image quality and be tested with full/partial patterns, BUSY assertion/release, ghosting and endurance. Do not invent LUT bytes, alter voltage rails or bypass BUSY. If no supported waveform reaches 333ms, accept the physical limit or evaluate a different panel.
7. **Long-run optical qualification:** bounded 100/500/1000-update tests with explicit operator confirmation; photograph/score contrast and ghosting at intervals; include alternating black/white, high-contrast checkerboards, small moving regions, full-screen recovery and power-off. Record ambient/panel temperature and supply conditions. A lack of visible damage in one 100-frame run is not an endurance guarantee.
8. **Power and timing instrumentation:** use a logic analyzer/oscilloscope to verify PC0 SCK, PC2 SDA, PC3 CS, PB2 DC and PB4 BUSY; measure actual SCK frequency, setup/hold, CS/DC boundaries, BIO FIFO drain and BUSY edges. Measure rail droop/current during full refresh. Software timestamps and GPIO readback are not substitutes for independent electrical measurement.
9. **Renderer/dirty-region regression:** retain golden framebuffer bytes and padding checks; test all 100 unique bird frames, edge clipping, last visible pixel, unchanged-frame no-op and exact FC post-write payload. Keep visual verification separate from controller RAM verification.
10. **Production architecture:** migrate from the current minimal-image BIO MVP to a trusted display service with enforced fixed-pin lease, caller authorization, crash revocation, fault-latched state, safe shutdown and narrow frame/present API. No untrusted app should receive raw GPIO/BIO/readback/waveform access.
11. **Documentation and release discipline:** pin BaoBAB/Xous/toolchain/feature flags/signing-key class; preserve loader/kernel/apps rollback; inspect UF2 addresses and hashes; prefer apps-only when kernel/loader are unchanged. Never treat developer-signed firmware as production security evidence.

### Final workstream decision

The current BIO write-only FC benchmark is sufficiently characterized for this development milestone. Stop routine FPS tweaking here. Resume this driver only for a specifically scoped qualification item above or a demonstrated defect. The next project can proceed without claiming that the outstanding items are complete.
