# BaoBaB Welcome — standalone Dabao device application

**Status:** first Xous executable candidate; target compilation and physical panel qualification are still required.

This package is deliberately separate from the host-test workspace. It is an out-of-tree Xous application pinned to Xous Core commit `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`.

## What this first executable does

- Starts as a standalone Xous application.
- Connects to the existing Xous Ticktimer and logging services.
- Reads the Xous build version from Ticktimer.
- Uses the existing `blitstr2` small and monospace fonts.
- Renders the Device page of the portable landscape 250×122 System Information view.
- Uses the portable framebuffer, e-paper controller and transactional display orchestration.
- Claims one available BIO core, FIFO1, FIFO2 and BIO pins 16/18/19 through the existing BIO resource manager.
- Uses BIO for the high-rate PC0/SCK, PC2/DIN and PC3/CS signals; PB2/DC, PB3/RESET and PB4/BUSY use the existing IOX HAL API.
- Runs the existing full F7 initialization/refresh path. It does not run diagnostics or partial refreshes automatically.

## Explicit MVP limitations

This is the first hardware integration candidate, not the final trusted display architecture.

- The BIO resource manager leases PC0/PC2/PC3. The inspected Xous revision has no general IOX pin lease for PB2/PB3/PB4. This MVP therefore assumes no competing app or service reconfigures those three control pins while Welcome is running.
- The e-paper transport is BIO-backed and write-only for this first display test. PC2 RAM readback is not implemented in this app.
- The app displays the Device information page only. Physical button navigation is not connected yet.
- Board identity is build metadata. Silicon stepping, board revision, Boot1 version, memory totals, firmware hash and signature status remain Unknown/Unavailable unless a supported runtime source is added.
- Patrick Hand is not included. The renderer uses the existing Xous blitstr2 small and monospace fonts.
- No separate resident HAL display service exists yet. This app is the sole display client/owner in the minimal Dabao app image. A future HAL-resident worker and comprehensive PB/PC pin lease are required before multiple applications can share the panel safely.
- The BIO SPI program has not yet been target-compiled or electrically qualified. The 100 kHz timing is derived from the BIO quantum configuration and must be measured on the physical board.

## Clean build prerequisites

1. A clean BaoBAB clone.
2. A clean Xous Core clone beside it, pinned to the exact revision below.
3. Rust toolchain matching the pinned Xous source.
4. The Xous custom target toolkit installed with `cargo xtask install-toolkit`.
5. `xous-app-uf2` from `xous-tools`.

The helper script checks the Xous commit and refuses a dirty or mismatched Xous checkout.

## Build

From the BaoBAB repository root:

```sh
bash apps/welcome-device/build-clean.sh
```

Or set an explicit clean Xous checkout:

```sh
XOUS_CORE_DIR="$HOME/Documents/Code/xous-core-clean" \
  bash apps/welcome-device/build-clean.sh
```

The script:
- Verifies the Xous checkout is clean and pinned.
- Installs the matching Xous compiler toolkit.
- Builds a clean matching Dabao `loader.uf2` and `xous.uf2` using `cargo xtask dabao --no-timestamp`.
- Builds `baobab-welcome-device` for `riscv32imac-unknown-xous-elf`.
- Packages the ELF with `xous-app-uf2`.
- Collects all three UF2 files in `apps/welcome-device/candidate/` and writes SHA-256 checksums for the ELF and all firmware images.
- Compares the candidate loader with the known-good backup when that backup directory exists.

The script does **not** flash the device.

## Firmware compatibility and update

The Xous kernel and application must use the same pinned ABI revision. The currently running device reported Xous `v0.10.1-0-gbcfdca404`, matching the source revision used here, but the previously flashed kernel was built from a dirty local tree. Before treating it as a reproducible pairing, rebuild/verify the matching kernel from the clean pinned source or inspect the exact candidate build metadata.

The currently running Xous image was built from a local worktree that contained uncommitted changes, even though its version string matches the pinned revision. Therefore the first reproducible candidate must use the clean `xous.uf2` built by this script, not assume the running image is byte-for-byte equivalent. Compare the candidate loader with the known-good backup; if identical, retain it. Flash the clean Xous image and Welcome `apps.uf2` only after the target build succeeds, the hashes are recorded, and the Boot1 update mechanism/partition mapping is confirmed. Do not update Boot0 or Boot1. Preserve the known-good firmware backup.

## Source links

- [Xous out-of-tree application guidance](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/README-baochip.md)
- [BIO API and resource manager](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-api/src)
- [BIO HAL client](https://github.com/betrusted-io/xous-core/blob/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/bao1x-hal/src/bio.rs)
- [blitstr2 font API](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9/libs/blitstr2/src)
- [Authoritative physical wiring plan](../../hardware/WIRING_PLAN.md)
- [Xous display transport design](../../docs/design/XOUS_DISPLAY_TRANSPORT.md)

## Acceptance gates

- [ ] Host portable tests pass.
- [ ] Xous target app compiles from a clean checkout.
- [ ] App ELF and apps.uf2 are produced and hashed.
- [ ] The app image contains a unique BaoBaB Welcome marker.
- [ ] The running kernel/service ABI is verified against the pinned revision.
- [ ] First boot succeeds without a panic.
- [ ] E-paper reset, BUSY assertion/release and full refresh are measured.
- [ ] The Software System Information page appears in landscape orientation.
- [ ] No unrelated audio/BIO resource is disturbed.
- [ ] PB2/PB3/PB4 ownership is upgraded before multi-app production use.

Until these gates are complete, this package must be described as a candidate, not a working physical MVP.

## Xous application packaging convention: keep the console

The pinned Xous source at revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9 uses the Dabao detached-app builder. The upstream xtask dabao path builds the local dabao-console ELF and creates a detached image. Its current implementation does not pass prebuilt BinaryFile cratespecs into create_detached_image, so the BaoBAB build script follows the exact upstream packaging tools directly: xous-create-detached-app accepts repeated --inif ELF arguments, then xous-sign-image signs the combined app image.

The development image therefore includes both:
- dabao-console — the upstream USB serial REPL and hardware diagnostics.
- baobab-welcome-device — the BaoBaB System Information / e-paper application.

The build helper first compiles Welcome, then runs cargo xtask dabao dabao-console to build the matching kernel/loader and upstream console ELF. It then calls the same xous-create-detached-app and xous-sign-image tools used by the pinned xtask, passing both the console ELF and Welcome ELF. It does NOT call xous-app-uf2 for the final image. That standalone tool produced a single-process app image and was the reason the console disappeared in the previous hardware test.

The console is a permanent development/recovery app in this development image. Welcome must never replace it. The combined app image is checked for both process-name markers before it is accepted.

## Boot logging

Build with Cargo feature debug-boot (enabled by build-clean.sh). The Welcome app sets the Xous log level to Debug and emits ordered checkpoints:

- [WELCOME-BOOT 00..09] for log service, Ticktimer, system information, transport, framebuffer, refresh and resident state.
- [WELCOME-BOOT BIO 00..07] for BIO/IOX connection, resource grant, pin setup, BIO core, mapping, run state and FIFO handles.
- [WELCOME-BOOT FAIL] for initialization or display failures.

The application no longer panics merely because the BIO display transport cannot initialize. It logs the failure and remains resident, leaving the console available for inspection. The console itself is a separate process in the same detached image and continues to provide the USB serial REPL.

The Xous log service is initialized before Welcome's structured boot messages. Use the console's USB serial connection to inspect the boot output. The console remains the recovery interface even when the e-paper is blank.

## Current candidate build

Run:

```sh
XOUS_CORE_DIR="$HOME/Documents/Code/xous-core-clean" \
  bash apps/welcome-device/build-clean.sh
```

The resulting candidate/apps.uf2 must contain both dabao-console and baobab-welcome-device. The script checks both markers and records source revisions and SHA-256 checksums. It builds a complete matched loader/kernel/application set but does not flash it.

**Do not flash an apps image that contains only Welcome.** The console marker is a mandatory acceptance gate.

The pinned upstream USB console hook requests the Xous log server's USB mirror when the console starts. With the console included, Welcome's Debug-level records are mirrored to the same USB serial console, while the console REPL remains available for commands.
