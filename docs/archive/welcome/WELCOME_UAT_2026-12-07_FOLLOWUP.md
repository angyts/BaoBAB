# Welcome UAT — 2026-12-07 follow-up session

## Source
User-provided browser console export: `baobab-session (2).log` (709 lines). This note records only evidence visible in that export and the user's contemporaneous observations. It is not a new firmware qualification.

## Confirmed from this session log
- Browser serial connected and console booted.
- `app status welcome` reported ready; PB4_BUSY=0, TX_FIFO=0, RX_FIFO=0, last_error=0.
- Client birdsong request 1 completed with `result=Pass evidence=HumanConfirmed`; browser received the event and sent `app audio-result 1 PASS`.
- Button qualification reached completed mask `0x1ff` and logged all nine press/release pairs PASS.
- Haptic logged `result=Pass evidence=HumanConfirmed`.
- Motion logged `gravity_range_seen=true accel_axes=111 gyro_axes=111` and `observed=true; calibration not tested`.
- Client birdsong request 2 also completed with `result=Pass evidence=HumanConfirmed`.
- Display suite eventually logged `display suite completed successfully` and `WELCOME-EPAPER result=Pass evidence=HumanConfirmed`.

## New user observations
1. System information page changes feel slow.
2. Screen/display test appears to freeze on its first start.
3. On a subsequent attempt, the starting animation/square appeared stationary instead of moving.
4. User ran out of time and stopped testing; this session is intentionally left as an incomplete UAT, not accepted as a clean final pass.

## Display-test timing evidence
The display suite is synchronous and lengthy:
- Full-white D7: 5,732 ms.
- Full-black D7: 5,729 ms.
- Four-corner edge pattern: 4,376 ms.
- Regional square step 0: 4,373 ms.
- Regional square step 1: 793 ms.
- Eight RAM patterns across two planes: each about 4,010–4,015 ms (roughly 32 seconds total).
- Four-frame animation benchmark: 6,470 ms total.
- Whole display suite: 110,869 ms.
- It ultimately reported success and the e-paper result was HumanConfirmed PASS.

This duration explains why the UI can look frozen even while the test runner is working. The first regional square step is notably slower than the second, so the apparent stationary square may be the long first update or a missing visual difference between frames. The log alone cannot determine which; inspect the test frame coordinates/pattern and display-service scheduling before changing transport code.

## Important button completion finding
The log contains a later button test in which all nine pairs passed, but the completion screen dismissal waited the full 30-second timeout. A second later button attempt also waited the full 30 seconds. The user had reported the final button caused a lag; the current completion-confirmation UX still needs investigation. Do not assume the user pressed Select incorrectly. Review the raw-only worker state and confirmation debouncer handoff; specifically, the input worker's diagnostic mode and local raw scan may be racing for GPIO ownership or may not provide a fresh neutral-to-Select transition after the final test key.

## System information navigation
The user reports page changes are slow. The log shows repeated partial refreshes, but does not contain isolated page-transition timing. Measure each navigation present duration and compare the chosen e-paper partial-refresh path against the expected waveform/update policy. Do not remove safety limits or change SPI transport without evidence.

## Browser console echo
The log visibly contains duplicated/repeated typed command echo (e.g. `appp statuus weelcome`, `app audio-rresult 1 PASS`, `appp auddioo-rresuultt 2 PASS`) while the command parser still processed the intended commands and firmware returned accepted results. This remains a client/serial echo presentation issue, not evidence of failed device command execution.

## Next investigation priorities
1. Button completion screen: diagnose why confirmation waited the full 30 seconds; avoid blocking the input worker or concurrently scanning its GPIO matrix.
2. Display test UX: show named phases and progress (e.g. Full white, Full black, RAM patterns 3/8, animation 1/4) and an honest elapsed-time estimate; avoid calling it a freeze when the bounded test is still executing.
3. Regional-square animation: verify each frame actually changes its framebuffer coordinates and that the display tracker sees a changed region; add per-frame coordinates, framebuffer-diff count and present elapsed time to logs.
4. System information: instrument page transitions and optimize only after measuring.
5. Bird playground: retest startup responsiveness separately; current log contains many input-cancelled warnings around startup/focus changes.
6. Browser serial echo: investigate how typed input is echoed/duplicated without changing the command payload semantics.

## Status
- This session's audio, nine-button sensing, haptic, motion six-axis smoke test, and eventual display suite have positive evidence in the log.
- The display suite is functionally reported PASS but has unacceptable perceived responsiveness (about 111 seconds).
- System information responsiveness is user-reported slow and not yet quantified.
- Button completion confirmation remains defective or at least confusing (30-second timeout observed).
- Regional-square motion/animation remains visually unverified by this log.
- No firmware changes are made by this documentation checkpoint. Further code changes require a fresh build and physical retest.
