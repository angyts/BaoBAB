# BaoBaB Welcome: GitHub source of truth and clean build workflow

**Decision:** 2026-12-05  
**Canonical application repository:** `angyts/BaoBAB`, branch `main`  
**Pinned Xous API baseline:** `betrusted-io/xous-core` revision `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`  
**Status:** source-of-truth decision and clean-checkout instructions; not yet a runnable firmware application.

## 1. Source-of-truth policy

- Welcome application source, portable display logic, diagnostic model, metadata model, design specifications and build instructions live in `angyts/BaoBAB`.
- Xous API dependencies must be pinned to an explicit upstream Xous revision. Do not silently build against whatever happens to be in a developer's local checkout.
- The local `xous-core` working tree and its console experiments are not canonical. The Welcome MVP must not depend on uncommitted `dabao-console` changes.
- Any Xous integration needed by Welcome must either be implemented in BaoBAB as an out-of-tree app or submitted as a separately reviewed, committed Xous change. Do not rely on private local patches.
- Every tested firmware image must be traceable to a BaoBAB commit and a pinned Xous revision.

## 2. Do not destructively clean the existing checkout

The existing local `~/Documents/Code/xous-core` tree contains uncommitted and untracked experiments. Do not run `git reset --hard`, `git clean -fdx`, delete the directory, rewrite its history, or force-push over it as part of the Welcome MVP.

A fresh clone gives a clean and reproducible build without destroying potentially useful work. Keep the old directory as an archive until the new build has booted and the known-good firmware recovery path is confirmed.

## 3. Create clean source checkouts side by side

From macOS Terminal:

```sh
cd ~/Documents/Code

git clone https://github.com/angyts/BaoBAB.git BaoBAB-clean
git clone https://github.com/betrusted-io/xous-core.git xous-core-clean

cd xous-core-clean
git checkout bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9

git status --short
git rev-parse HEAD

cd ../BaoBAB-clean
git status --short
git rev-parse HEAD
```

Expected:
- Both working trees are clean.
- Xous is exactly pinned to the revision above.
- BaoBAB is checked out from its canonical `main` branch.

If these directories already exist, choose new suffixes rather than deleting or overwriting them.

## 4. Build discipline

The current `apps/welcome` crate is a host-testable `no_std` library. It is **not yet a Xous executable** and must not be passed to `xous-app-uf2` as though it were an ELF application.

The out-of-tree Xous app model is documented in upstream `README-baochip.md` and demonstrated by `bunnie/dabao-console`:
- Pin Xous git dependencies to the same exact revision.
- Build a standalone Xous application ELF for `riscv32imac-unknown-xous-elf`.
- Convert the ELF into `apps.uf2` with `xous-app-uf2`.
- Build the matching Xous kernel image from the same pinned Xous revision.
- Do not mix a new app ELF with an incompatible kernel/loader ABI.

Before a flash candidate is accepted:
1. Host unit tests pass from the clean BaoBAB clone.
2. The standalone Welcome ELF builds for the Xous target.
3. The app image is generated from that ELF and contains a unique Welcome build marker.
4. The matching Xous image is built from the pinned Xous revision and includes every required service.
5. The three UF2 artifacts are hashed and recorded with the source commits.
6. Existing known-good firmware and checksums remain untouched.
7. The exact update mechanism and partition accepted by Boot1 are confirmed before sending bytes.

## 5. First MVP scope

Do not port the console app or copy its command shell.

Build a dedicated, minimal Welcome application:
- Xous application entry point and lifecycle.
- Read-only System Information screen, landscape 250×122.
- Actual e-paper transport adapter with exclusive hardware ownership.
- Basic physical button navigation.
- Build identity and version metadata only where a supported source exists.

Do not add the full diagnostic suite, TRNG raw access, cryptographic hardware tests, USB debug console, or companion protocol to the first flash candidate.

The existing portable `display.rs`, `epaper.rs`, `display_service.rs`, `softspi.rs`, `system_info.rs`, and `system_info_view.rs` are reusable building blocks. They do not by themselves provide the Xous entry point, HAL-backed transport, font adapter, input event loop or app packaging.

## 6. Hardware safety

- Do not update Boot0 or Boot1.
- Do not use lifecycle, lockdown, developer-mode or key-management commands.
- Do not erase or rewrite the old firmware backup.
- Prefer a clean clone over destructive Git cleanup.
- Only flash a verified app/kernel combination built from the recorded commits.
- Preserve recovery instructions and verify checksums before and after copying candidate artifacts.

## 7. Evidence record

For each candidate build, record:
- BaoBAB commit SHA.
- Xous commit SHA.
- Rust toolchain version.
- Build command and feature set.
- ELF SHA-256.
- `loader.uf2`, `xous.uf2`, and `apps.uf2` SHA-256.
- Physical test result and serial boot log reference.

A successful host test is not evidence of a successful target build. A successful target build is not evidence of successful physical display operation.




## 8. Current standalone Welcome candidate

A target-specific executable candidate now exists at `apps/welcome-device/`. The portable `apps/welcome` crate remains a library. The executable is pinned to Xous Core `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9` and uses the existing HAL BIO service for bulk SoftSPI on PC0/PC2/PC3, plus IoxHal for PB2/PB3/PB4. See [apps/welcome-device/README.md](../../apps/welcome-device/README.md).

This is not yet a verified target build. The first build must be run from a clean checkout with `bash apps/welcome-device/build-clean.sh`. The resulting ELF and `apps.uf2` must be hashed and checked for a unique Welcome marker. Do not flash until target compilation succeeds and the running kernel/service ABI is confirmed. The MVP lacks a general IOX lease for PB2/PB3/PB4, PC2 RAM readback, button navigation and Patrick Hand; it is a single-app bring-up candidate, not the final multi-app trusted display service.




## 9. Clean kernel is part of the first candidate

The currently running Xous image reports the pinned Git revision but was produced from a local checkout containing uncommitted changes. Its version string alone does not prove it is identical to the canonical source. The clean build script therefore runs `cargo xtask dabao --no-timestamp` against the exact pinned Xous checkout before building the out-of-tree app. It collects `loader.uf2`, `xous.uf2`, and the Welcome `apps.uf2` into one candidate directory with SHA-256 checksums. Compare the loader with the known-good backup; do not reflash it if identical. Flash the clean matching Xous and app images only after target compilation and partition procedure are verified.


## 9. Mandatory development console and multi-app packaging
The first physical Welcome test revealed that standalone xous-app-uf2 created an image containing only baobab-welcome-device, removing the upstream console. This is not acceptable for development. The pinned Xous Dabao builder has a dedicated detached-app flow: cargo xtask dabao <app-cratespec>... compiles/packages multiple apps into one signed detached image. It accepts named prebuilt binaries as name:path. The build script now includes dabao-console plus the prebuilt Welcome ELF in the same image, and verifies both markers. See apps/welcome-device/README.md.

The console is mandatory in every development image. Welcome must not be packaged as the sole process. A future production image may have a different policy only after a separate recovery interface is designed and tested.

## 10. Debug boot checkpoints
The Welcome debug-boot Cargo feature enables verbose ordered log checkpoints for startup, BIO resource acquisition, IOX setup, BIO initialization, FIFO handles, framebuffer rendering and display refresh. On display transport initialization failure, Welcome logs the error and remains resident rather than crashing. The USB serial console is a separate detached process and remains available for diagnosis. The candidate build script enables this feature and checks the combined app image before producing a candidate.

### Correction to multi-app detached packaging
The pinned xtask Dabao builder does not currently pass BinaryFile cratespecs into create_detached_image, even though its parser recognizes them. The BaoBAB clean build script therefore builds dabao-console with cargo xtask dabao dabao-console, then uses the exact upstream xous-create-detached-app tool with two --inif ELF arguments (console and Welcome), and signs the combined detached image using xous-sign-image. This detail is documented in apps/welcome-device/README.md. Both app markers are mandatory before candidate acceptance.