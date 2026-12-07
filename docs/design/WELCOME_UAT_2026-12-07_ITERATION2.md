# Welcome UAT — iteration 2, 2026-12-07

## Tested firmware and browser companion

The user reports that the current combined Rust/Xous firmware built and was flashed successfully, and that the local Vue companion loaded and connected to the device. The exact flashed BaoBAB commit is not present in the exported browser log; recover it from the local candidate-BUILD-INFO.txt / candidate-SHA256SUMS.txt before declaring an immutable firmware release checkpoint.

The exported browser session is the primary technical evidence for this iteration. The user also marked all 54 items in the interactive UAT checklist as checked. Those user confirmations are recorded separately from machine logs; not every checked item has an independent log assertion.

## Confirmed outcomes from the exported session

| Area | Evidence | Result |
|---|---|---|
| Browser USB connection | `[serial] connected`, console log stream | PASS |
| Console status | `welcome: ready; PB4_BUSY=0; TX_FIFO=0; RX_FIFO=0; last_error=0` | PASS |
| Client birdsong request 1 | `AUDIO_PLAY 1`, user heard audio, result accepted | PASS / HumanConfirmed |
| Client birdsong request 2 | `AUDIO_PLAY 2`, user heard audio, result accepted | PASS / HumanConfirmed |
| Nine-button matrix | completion masks reached `0x1ff`; all nine press/release pairs PASS | PASS |
| Haptic | `result=Pass evidence=HumanConfirmed` | PASS |
| Motion | `gravity_range_seen=true accel_axes=111 gyro_axes=111`; observed=true | PASS / HardwareReadback; calibration not tested |
| Console recovery | `app start welcome` returned ready; BUSY/FIFOs/error all zero | PASS |
| Browser reconnect | `[serial] disconnected` followed by `[serial] connected` | PASS |

Relevant raw log observations:
- Client audio request 1: request event, playback and accepted PASS result around log lines 27–44.
- Button qualification: masks progressed from `0x001` through `0x1ff`, then PASS around lines 68–81.
- Haptic human confirmation around lines 182–184.
- Motion six-axis observation around lines 196–199.
- Client audio request 2: lines 290–302.
- Console ready and activation: lines 393–404.
- Browser disconnect/reconnect: lines 410–412.

## UAT issues reported by the user

1. After the ninth / lower-right button, the application appeared to lag before returning to the menu. The log shows the old button routine restored an information page using D7 FullRefresh and took 29.625 seconds overall. This was a poor completion UX and expensive final refresh, not evidence that the nine-button scan failed.
2. System information navigation was unintuitive. The user wants Up/Down to change pages and Left to return. Right should not navigate.
3. The global diagnostic summary contains many NOT RUN records after the motion test. This is expected for unrelated tests, but sending the user to that global summary made it look as if the motion test had not run.
4. Bird playground input felt sluggish initially, then normal. The log contains repeated input cancellation warnings, especially before the first stable sample and around focus resets. The initial neutral/debounce guard is intentional to avoid phantom or held-key activation; do not simply remove it.
5. Browser console input echo contains duplicated/repeated characters in some lines (for example the typed audio-result command), while the actual parsed command and device result were correct. Investigate serial echo/line discipline separately; do not assume diagnostic command corruption.
6. The motion test took about 14.5 seconds because e-paper progress updates are synchronous. This is accepted for now; do not represent the 8-second sample loop as total wall-clock time.

## Fixes committed after this UAT

- `806378c`: dedicated button-completion and motion-result renderers.
- `a15a372`: button test now displays a completion page and waits for a fresh Select press/release (bounded 30 seconds) instead of immediately restoring an information page with a D7 full refresh.
- `6bc8fe7`: system-information footer simplified to Up/Down for page navigation and Left for back; Right no longer changes pages.
- `5db5a4c`: motion test captures final gravity/accelerometer/gyroscope masks, displays a focused motion result, and returns to the Hardware Tests menu on Select/Left.
- `28a4c44`: input worker no longer emits repeated cancellation notifications before its first sample or on every main-loop poll during one stale-sample interval.
- `fa454f9`, `659ec8a`, `cecf1b2`: arm button completion confirmation on neutral release and update call sites.

## Still needs verification

- Compile the latest main and run all CI checks.
- Flash the resulting candidate (apps image only; do not reflash known-good loader).
- Confirm the button completion screen is readable, waits for a fresh Select press/release, and returns to Hardware Tests without a long full refresh.
- Confirm system info: Up/Down changes pages, Left returns, Right is inert.
- Confirm motion result screen shows gravity and each final axis bit, then returns to Hardware Tests.
- Re-test initial bird playground responsiveness after boot; compare input-cancellation logs before/after worker change.
- Investigate duplicated console echo separately.
- Preserve the exact build commit and candidate hashes from the local build manifest.

## Qualification boundaries

- ClientAudio PASS means the user heard computer-generated browser audio. It is not native speaker/amplifier/codec qualification.
- Motion PASS means gravity plus movement thresholds were observed on all six axes. It is not calibration or accuracy qualification.
- The 29.625-second button-test duration belongs to the previous implementation and must be remeasured after the completion-screen fix.
- User-checked UAT boxes are not automatically equivalent to machine-verified evidence.
- No RGB LED or touch drivers are required for this MVP.


## Follow-up session

Additional physical observations and timing evidence from the subsequent browser-console export are recorded in [WELCOME_UAT_2026-12-07_FOLLOWUP.md](WELCOME_UAT_2026-12-07_FOLLOWUP.md). The display suite eventually reported PASS but took 110.869 seconds; system-information navigation felt slow; the regional square appeared stationary on a later attempt; and the button completion confirmation waited for its 30-second timeout. These are open usability defects, not accepted final behaviour.
