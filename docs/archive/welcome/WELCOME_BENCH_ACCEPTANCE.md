# Welcome development MVP bench acceptance

Do not flash until the selected commit passes portable tests and target compilation. Use the documented clean combined build; verify candidate hashes and preserve the known-good loader. No production keys or security applications.

## Boot and UI
- Record commit, candidate hashes, board revision if known, and console boot logs.
- Verify landscape screen, all nine button press/release pairs, navigation responsiveness and display sleep/image retention after unplugging.
- Run haptic and display tests with physical confirmation.
- Rotate about all three axes during motion test; record gravity and six-axis evidence.
- Native audio remains unqualified. Browser playback is not speaker evidence.

## Console
Run individually, recording actual output and elapsed times:
- `app status welcome`
- `app test integrity`
- `app test usb 1234abcd` (compare received challenge)
- `app test mmu` (unmatched virtual addresses are inconclusive)
- Review software crypto backend labels and timing, RTC progression, SRAM, TRNG and BIO outcomes.
- BIO resources occupied by the display may be unavailable; never forcibly reclaim them.
- Stop on unexpected memory corruption, failed resource cleanup or display fault; preserve logs.

## Vue
Build and launch companion/web locally. Close tio before connecting. Check logs, command input, export, disconnect/reconnect, browser audio and bounded PCM transfer. PCM receipt is not physical playback. Do not use production secrets.

## Acceptance boundaries
DMA transfer adapters, stronger MMU handshake and protected mapping denial probes remain outstanding. Live RRAM/security evidence and native audio remain unavailable until supported and qualified. Production USB consent remains deferred. Record PASS only for observed evidence; do not infer hardware acceleration from software crypto results.
