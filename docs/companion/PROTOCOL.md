# BaoBaB browser companion serial protocol

Version 1 is line-oriented UTF-8 over the existing USB CDC console at 1,000,000 baud. Device event lines may contain logger prefixes; the companion finds the protocol marker within each line. The browser must be the only serial-console owner during companion use; close `tio` first.

## Device-to-browser audio request

Welcome emits:

```
BAOBAB/1 EVENT AUDIO_PLAY <numeric-request-id> birdsong
```

The browser plays a short original synthesized bird-call sequence using Web Audio and asks the user whether it was audible. No PCM is transferred to the device.

## Browser-to-device result

The browser uses the existing custom Xous console overlay command:

```
app audio-result <numeric-request-id> PASS
app audio-result <numeric-request-id> FAIL
app audio-result <numeric-request-id> INCONCLUSIVE
```

The command forwards the result to the Welcome control service. Request IDs are 1–10 decimal digits. Only the currently outstanding ID is accepted, once. Welcome expires unanswered requests after 30 seconds and emits:

```
BAOBAB/1 EVENT AUDIO_EXPIRED <numeric-request-id>
```

The companion then clears the stale confirmation UI. Duplicate, stale, malformed and out-of-range results must not create PASS.

## Starting the test

- On device: Hardware tests -> Audio -> Select.
- From console: `app test audio`.

The browser must already be connected. If not, the device times out and records INCONCLUSIVE.

## Evidence semantics

This test records `ClientAudio` separately using `HumanConfirmed` evidence. PASS means the user confirmed hearing audio from the computer. It does not qualify the BaoBaB native speaker, amplifier, audio codec or any device-side audio hardware. The existing native `Audio` diagnostic remains UNAVAILABLE until an on-device output path is qualified.

## Security and bounded behaviour

- No arbitrary shell commands are accepted by the firmware audio IPC; only the fixed console subcommand and three enumerated outcomes are supported.
- The request ID must match the sole pending request.
- Only one request can be pending.
- Device timeout is 30 seconds.
- Audio is generated locally by Web Audio; no microphone or network access is used.
- Do not send PCM samples for this test.
