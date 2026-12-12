# Welcome physical checkpoint — 2026-12-06

**Status: known partly working development firmware; not MVP acceptance or production qualification.**

Reference commit: [d0ad8d358611dff68e66db9b25aeb031530a38cf](https://github.com/angyts/BaoBAB/commit/d0ad8d358611dff68e66db9b25aeb031530a38cf). This document is committed on main; it does not certify subsequent main commits.

## Build and physical evidence
Owner built the historical checkout using the clean combined Dabao procedure. Executable, loader.uf2, xous.uf2 and apps.uf2 integrity checks passed; loader matched known-good loader and was not to be reflashed. Console reported Xous v0.10.1-0-gbcfdca404. Exact candidate hashes were not supplied in chat; retain local candidate-SHA256SUMS.txt, candidate-BUILD-INFO.txt and candidate-process-inventory.txt.

A loose physical connection was discovered during troubleshooting. Before repair, Xous GPIO activation failed with BusyTimeout, PB4 high; independent MicroPython SoftSPI/reset experiment also showed BUSY high before reset, after reset and after one second. After repair, MicroPython reported BUSY low at all three observations; Xous initialization, software reset and F7 BUSY assertion/release completed. This strongly supports a physical cause for that incident, not proof that every prior software failure was physical. Exact loose pin was not identified in the supplied evidence.

Wiring reference: PC2 SDA, PC0 SCK, PC3 CS, PB2 DC, PB3 RESET, PB4 BUSY; blue V1.5 adapter. Exact panel identity remains unconfirmed.

## Qualified observations
- Automatic Welcome boot, USB CDC console and page navigation worked, though navigation usability failed.
- GPIO display suite: D7 white 5728 ms, black 5729 ms; clipping/four-corner 4371 ms; regional squares 4373 and 794 ms. Both 4000-byte RAM planes passed four patterns each (8/8); RAM restored to current framebuffer. Optical correctness is separate from RAM integrity.
- GPIO selection succeeded but left controller uninitialized; explicit activation required.
- GPIO-to-BIO handoff: Core0, FIFO1/FIFO2, mask 0x000d0000; quantum 1 MHz, target SCK 500 kHz. Controller-only init 204 ms, D7 base 1886 ms. 100 frames: present 40914 ms, wall 40934 ms, sustained 2.44 FPS, maximum reported 2.46 FPS. Owner saw normal moving image. BIO retained on success. BIO RAM readback not qualified; direct BIO boot not established.
- Fast B1/91 init 122 ms, C7 full-frame partial 1816 ms, success.
- Ghost suite: full 1884 ms, partials 505/504/502 ms, success; optical endurance not established.
- Four-frame animation: 525/414/2119/411 ms; third frame F7 full refresh; total 3469 ms, average 1.15 FPS, maximum 2.43 FPS. Owner saw flash; repeat looked normal. Inherited refresh budget is a plausible cause. D7 result screen followed benchmark.
- Nine physical button press/release pairs passed (mask 0x1ff). After diagnostic, identical sequence appeared in normal input handler; suspected queued-event replay. Console remained responsive and page navigation worked afterward.
- Haptic: owner did not feel Welcome pulse (32,100); console haptic pulse 127 200 was perceptible. Hardware works; integrated confirmation flow not accepted.
- Motion: two runs ~8107 ms each, gravity_range_seen=true, accel_axes=000 gyro_axes=000, movement observed=false. Inconclusive, not proof of failed sensor; no calibration qualification.
- Native audio, touch, RGB LED, integrated integrity and remaining silicon tests not physically qualified in this session.

## Outstanding usability defects
Ten-screen carousel is difficult to navigate. Chicken controls overlap navigation; some pages appear stuck. Normal F7 path logs 180-second cooldown; console page next entered this path. Automatic sleep/wake also requires a fresh base. Repeated input cancellation warnings and diagnostic-era event replay need investigation. Diagnostic black square can remain visible; restoring RAM does not necessarily restore optical display. app start welcome does not reliably recreate boot screen.

## Next development scope
Implement a simple hierarchical home menu with separate bird playground, passive system information, individual hardware tests, integrity and results. Consistent up/down/select/back controls, clear test instructions and progress, explicit unavailable results, reruns, return to parent menu. Keep display awake during interaction; avoid blocking normal navigation on F7 cooldown. Verify panel guidance before relaxing waveform safety constraints; do not bypass strict BUSY timeouts. Establish consistent animation base/budget outside measured interval. Isolate diagnostic input ownership and release/drain stale events. Use perceptible bounded haptic settings and human confirmation. Motion needs visible instructions and result. Preserve qualified GPIO/BIO transport sequences; direct BIO startup and readback remain separate research.

## Further research and acceptance
See WELCOME_MVP.md, WELCOME_BENCH_ACCEPTANCE.md, SILICON_SELF_TEST_PLAN.md, WELCOME_HANDOFF.md and ../performance/BIO_Epaper_SPI.md. Preserve existing research and failed experiments. Remaining work includes exact panel identification, waveform/endurance/ghost recovery, sleep/wake and power measurements, transport ownership/repeated handoff, BIO readback, native audio, silicon test evidence (DMA/MMU/RRAM/security limitations), and production USB consent (deferred). Unsupported tests must report UNAVAILABLE; no fabricated PASS, no production keys, no destructive operations. Companion and production debug permission integration remain deferred.

Do not label the application complete until the owner can navigate and run supported tests on-device. Compile and physically qualify any new candidate before promoting it. No automatic flashing.


## Development usability commits — 2026-12-06
Subsequent main commits after the physical reference:
- d5172e8: keep Welcome display awake; set integrated haptic pulse to 127/200 ms based on owner's console-observed vibration.
- b60823e and c46bd6d: add separate interactive presentation API with a bounded 100-partial-update budget and route Welcome presentation through it. The 100-update budget is an experiment based on the 100-frame BIO benchmark, not panel endurance qualification.
- afc30b9: set normal F7 cooldown to zero globally at owner's explicit request, accepting potential screen wear.
- 422edd2: add production TODO documenting panel identity/waveform/endurance requirements and warning that zero cooldown is not production-qualified.
- 449ecd0: add compact landscape menu renderer.
- b626f3c and 39464b5: add and export a hardware-independent hierarchical menu model; 1e0ca6c preserves the selected test action through its instruction screen.

Important: the new renderer and menu model are not yet wired into the live Xous main.rs input loop. The old ten-screen carousel remains the runtime UI. The menu model has host unit tests authored but has not been compiled or run in this environment. Do not claim the hierarchical menu is implemented or physically usable yet.

Outstanding before a usable menu candidate:
1. Integrate MenuModel with device main loop and render_navigation_menu.
2. Map Up/Down/Select/Left to selection/open/run/back; preserve bird playground gestures only within playground.
3. Wire each test action to actual adapter and show instructions/progress/result; do not mark unimplemented tests PASS.
4. Suspend ordinary queued input delivery while diagnostics own raw matrix scanning, then reset and require neutral release before resuming.
5. Restore parent menu after diagnostics and console test commands.
6. Ensure motion sampling is non-blocking or shows progress; current 8.1-second gravity/axis sample with zero accel/gyro axes is inconclusive.
7. Compile clean combined firmware and run cargo tests; owner must physically verify before flashing/promoting.
