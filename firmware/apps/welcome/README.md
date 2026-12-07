# BaoBaB Welcome

Portable Welcome core plus a separate runnable Xous target in [`../welcome-device`](../welcome-device/README.md). The device target presents the passive landscape System Information page once at boot using the GPIO display backend; hardware tests remain explicit user actions. See [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) for the feature inventory and remaining completion gates.

## Host tests

From the BaoBAB repository on main:

```sh
git status --short
git switch main
git pull --ff-only origin main
cargo test -p baobab-welcome
```

Preserve local changes before switching branches. No device connection or flashing is required. The separate Xous checkout remains the firmware build environment.

## Artwork

Use the generated hand-drawn tree-and-bird storyboard as temporary design reference until the owner supplies final Wacom illustrations. Keep artwork independent of application logic. Patrick Hand is the approved UI font; use monospace for exact security-critical values. See ../../docs/design/VISUAL_IDENTITY.md and ../../docs/design/WELCOME_MVP.md. Binary storyboard and runtime assets are not yet included.


## Portable diagnostic model

`src/diagnostics.rs` defines a fixed-capacity, no-heap report model with explicit NOT_RUN, PENDING, PASS, FAIL, SKIPPED, UNAVAILABLE and INCONCLUSIVE states. It records evidence class, duration, stable error code, attempts, firmware artifact digest slot and optional silicon stepping. PASS requires evidence; visible haptic/e-paper/audio PASS additionally requires human confirmation or hardware measurement. The 47 test IDs are an inventory only: they do not mean the hardware tests or drivers exist yet.

`src/lib.rs` tracks all nine physical matrix contacts (four cardinal directions, Select/centre and four diagonals) with required press/release pairs. The hardware adapter still needs to supply debounced, ambiguity-checked events.



## Device display and silicon test requirements

The Baochip e-paper UI is **landscape 250×122 logical pixels**. Its native controller buffer is stored rotated as 122×250 with a 16-byte stride. Only the companion client is portrait. See [WELCOME_MVP.md](../../docs/design/WELCOME_MVP.md).

The silicon plan includes explicit CPU, allocated-SRAM, read-only RRAM, TRNG, cryptographic known-answer, BIO core/FIFO, DMA and read-only security checks. The diagnostic IDs are not hardware implementations. See [SILICON_SELF_TEST_PLAN.md](../../docs/design/SILICON_SELF_TEST_PLAN.md) and [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md).


The 47-entry inventory includes separate TRNG bounded-output/health checks and cryptographic known-answer tests for SHA-256/hash, HMAC-SHA256, AES, Ed25519/public-key and modular arithmetic, plus SCE DMA. These are report IDs only until the exact Xous driver APIs and safe KAT implementations are integrated. Unsupported operations must be reported UNAVAILABLE. See [SILICON_SELF_TEST_PLAN.md](../../docs/design/SILICON_SELF_TEST_PLAN.md).

**Display orientation:** device panel is horizontal/landscape 250×122. The framebuffer maps those logical coordinates into native controller RAM 122×250 using the tested rotation. Only the companion client is portrait.





## Passive System Information model

`src/system_info.rs` provides a fixed, read-only snapshot for the separate System Information screen. It contains no hardware access and cannot run tests. Every field distinguishes Known, Unknown and Unavailable and carries provenance. It supports three pages: Device, Software, and Memory/Provenance. The eventual Xous adapter must populate only values from verified sources; do not infer stepping, board revision, memory totals or signature status. The Xous ticktimer API provides a build-generated Xous version string; the current process heap size is not system-wide free memory.




## Landscape System Information renderer

`src/system_info_view.rs` renders the three System Information pages into the existing 250×122 logical framebuffer. It is host-testable and uses a `GlyphSource` adapter boundary: the Xous integration should adapt the existing `blitstr2` glyphs rather than introduce a second font engine. The current Xous font set includes regular/small/mono/tall styles; Patrick Hand is still a separate custom font asset/integration task. Values are clipped at the right panel edge, unknown/unavailable remain distinct, and the existing `FrameTracker` can derive partial updates by comparing rendered frames. The renderer itself performs no Xous IPC or hardware tests.




## Canonical source and clean build

GitHub `angyts/BaoBAB` `main` is the canonical source for Welcome. The Xous dependency baseline is pinned to `betrusted-io/xous-core` commit `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`. The local experimental `dabao-console` checkout is not a dependency and must not be used as the source of Welcome behavior. Use a fresh side-by-side clone rather than destructive cleanup of an existing Xous worktree. See [SOURCE_OF_TRUTH_AND_CLEAN_BUILD.md](../../docs/design/SOURCE_OF_TRUTH_AND_CLEAN_BUILD.md).




## Standalone Xous device candidate

The portable core remains in this crate. The target-specific executable in [`../welcome-device`](../welcome-device/README.md) is pinned to Xous Core `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9` and uses the existing blitstr2 fonts. Its default GPIO/IOX PC2 SoftSPI backend is the physically qualified fallback; the BIO FIFO backend remains explicitly opt-in. The app renders the Device page in landscape 250×122 and attempts one passive full F7 presentation at boot. This boot display is not a diagnostic and does not run hardware tests. If transport or presentation fails, Welcome remains resident for console status/retry. Target builds and BIO write-path benchmarks have passed; the new boot-time System Information presentation still requires physical confirmation on the board.
