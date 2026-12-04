# BaoBaB Welcome

Native device diagnostics core. This is not yet a runnable Xous application.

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
