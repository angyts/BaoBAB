# BaoBaB Welcome

Native device diagnostics core. **This is not yet a runnable Xous application.** See [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) for the honest feature inventory and remaining completion gates.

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

`src/diagnostics.rs` defines a fixed-capacity, no-heap report model with explicit NOT_RUN, PENDING, PASS, FAIL, SKIPPED, UNAVAILABLE and INCONCLUSIVE states. It records evidence class, duration, stable error code, attempts, firmware artifact digest slot and optional silicon stepping. PASS requires evidence; visible haptic/e-paper/audio PASS additionally requires human confirmation or hardware measurement. The 32 test IDs are an inventory only: they do not mean the hardware tests or drivers exist yet.

`src/lib.rs` tracks all nine physical matrix contacts (four cardinal directions, Select/centre and four diagonals) with required press/release pairs. The hardware adapter still needs to supply debounced, ambiguity-checked events.
