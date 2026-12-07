# BaoBaB browser companion serial protocol

Version 1 is line-oriented UTF-8 over the existing USB CDC console at 1,000,000 baud. Each line ends in CR. Device event lines may contain normal logger prefixes; the companion searches for the protocol marker within the line.

## Handshake

Browser sends:

```
BAOBAB/1 HELLO
```

Device replies:

```
BAOBAB/1 HELLO OK 1
```

## Client-side audio request

Device emits:

```
BAOBAB/1 EVENT AUDIO_PLAY <request-id> birdsong
```

The browser plays the bundled-in-code synthesized bird-call sequence and asks the user whether it was audible. The browser responds:

```
BAOBAB/1 AUDIO_RESULT <request-id> PASS
BAOBAB/1 AUDIO_RESULT <request-id> FAIL
BAOBAB/1 AUDIO_RESULT <request-id> INCONCLUSIVE
```

Request IDs are 1–32 ASCII letters, digits, underscore or hyphen. Only one audio request may be active. Device must expire unanswered requests and record INCONCLUSIVE on timeout/disconnect. A browser response is a human observation about client audio only; it must never be accepted as evidence for the BaoBaB native speaker or amplifier.

## Required device-side work before end-to-end use

The Vue client and parser are implemented, but this protocol is not yet wired into the running firmware/console:
1. Welcome firmware must emit the HELLO response and AUDIO_PLAY event when the explicit Birdsong diagnostic starts.
2. The serial console command dispatcher must recognize the AUDIO_RESULT response and forward the bounded result to the Welcome control service. Ordinary unknown console commands cannot safely be assumed to route to the Welcome app.
3. Welcome must validate the request ID, accept one response for the outstanding request only, enforce a timeout, and record PASS/FAIL/INCONCLUSIVE with HumanConfirmed evidence.
4. Disconnect and stale/duplicate responses must not create PASS.
5. Native speaker availability remains a separate diagnostic and stays UNAVAILABLE unless a real on-device audio output path is qualified.

Do not send PCM samples to the device for this test. Playback occurs on the user's computer through Web Audio.
