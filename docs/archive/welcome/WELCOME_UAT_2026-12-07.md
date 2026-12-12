# Welcome UAT — 2026-12-07

## Checkpoints
- Historical physical baseline: d0ad8d358611dff68e66db9b25aeb031530a38cf.
- First hierarchical-menu UAT: 5fb9d820c09b2501872754fceb57ac4f566584e9.
- Repair candidate before this documentation commit: f2f00cc7984dd191c84da241227854a22b24ce08.
- First candidate: 119 portable tests passed, combined firmware built, candidate hashes verified, loader identical. Second candidate not yet compiled or physically qualified.

## Physical findings
Owner checked 32 of 38 UAT items; checked does not imply defect-free acceptance. Unchecked: dedicated button qualification, motion result recording, audio unavailable presentation, integrity start, detailed evidence readability and unavailable labelling.
Normal input observed all nine press/release pairs. Dedicated button test twice returned INCONCLUSIVE, taking 41.374 and 41.371 seconds. Four-update cap and synchronous rendering made it appear frozen; actual panel power-off not established.
Haptic and e-paper visual tests PASS with HumanConfirmed evidence. Eight display RAM patterns passed. Motion gravity detected; one attempt accel mask 001 and gyro mask 011, others zero; six-axis movement remains inconclusive.
CPU arithmetic/control flow, scheduler IPC, SRAM scratch/walking bits, TRNG availability/bounded output, four BIO cores and FIFO paths, BIO resource release, RTC progression, I2C presence and firmware identity reported PASS. Software SHA256, HMAC, AES, Keccak and secp256k1 checks passed in logs; do not infer hardware crypto acceleration. USB echo 1234abcd with IPC=true requires host comparison; MMU same virtual address test INCONCLUSIVE. Unsupported hardware APIs remain unavailable.
Welcome status ready, BUSY=0, FIFOs=0, last_error=0 observed. Historical logs also include older firmware and must not be attributed to this candidate.

## UAT defects and repair commits
- a490734: persistent button completion indicators, 60-second window, remove four-update cap.
- 078d906 / 91f55d3: return actual qualification outcome and record structured result.
- 6c7e7d1 / 237120a: background input worker accumulates completed gestures independently of rendering.
- 9448455 / 7b55dbf: information page cycling and explicit results navigation hint.
- f8dda61 / 203be48: display confirmation wording and noninteractive motion instructions.
- 4ef79fd: six subsystem result categories, preserve original evidence.
- e713836 / 48cf34a / f2f00cc: motion progress every ten of forty samples, cumulative axis indicators.

## Second UAT acceptance
1. Build clean candidate; run host tests; verify hashes and matching loader. Do not reflash loader.
2. Verify all nine button completion marks persist, quick presses during refresh are captured, timeout reports inconclusive, completion returns to menu without replay.
3. Verify information page shortcuts and footer fit.
4. Verify display confirmation instructions and successful return.
5. Verify motion progress and axis indicators, rotate safely around each axis; report actual outcome.
6. Verify result categories, record browsing, back navigation, software/hardware evidence distinction.
7. Regression check boot, bird playground, haptic, console recovery and integrity.
8. Record actual results before promoting candidate.

## Limitations and TODO
Motion refreshes are synchronous and extend sampling beyond eight seconds; progress is sample-based. Button worker changes need regression tests, including held entry key and ambiguous gestures. Display cooldown zero is a temporary owner-approved development override, not production qualification. Native audio and unavailable silicon adapters remain deferred. No RGB LED or touch expansion required. Do not infer secure erasure, attestation or full MMU isolation from smoke tests. No changes to SPI transports in this repair series.


## Iteration 2 follow-up

The subsequent physical session, browser audio integration, nine-button qualification, haptic confirmation, six-axis motion evidence, console recovery and remaining UX defects are recorded separately in [WELCOME_UAT_2026-12-07_ITERATION2.md](WELCOME_UAT_2026-12-07_ITERATION2.md). Do not merge the first-session 32/38 count with the later user-checked 54-item checklist; they are different UAT iterations. The latest post-UAT UX fixes are committed but require a fresh build and physical retest.
