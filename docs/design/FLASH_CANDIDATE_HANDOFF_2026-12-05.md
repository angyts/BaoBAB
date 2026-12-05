# Welcome MVP flash-candidate handoff — 2026-12-05

## Build identity

- Repository: `angyts/BaoBAB`, branch `main`
- Source commit used by CI: `d9588c0bd8adb31920fe0647c63aebbc79806e9c`
- Current main also includes the subsequent documentation-only engineering-log commit `a2346672c1ab88f09f9d79574c20fd4b51a107ee`.
- Xous source: `betrusted-io/xous-core` at `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`
- GitHub Actions: [run 99](https://github.com/angyts/BaoBAB/actions/runs/47522218621), completed successfully.
- Artifact ID: `15932749644`, name `baobab-welcome-device-d9588c0bd8adb31920fe0647c63aebbc79806e9c`.

## Verification completed

- Portable Welcome host tests: **85 passed, 0 failed**.
- Clean Xous kernel/loader build: passed.
- Welcome Xous target executable: compiled.
- Console overlay applied to a clean pinned Xous checkout and compiled.
- Detached app image process inventory: PID 1 `dabao-console`; PID 2 `baobab-welcome-device`.
- Signed combined `apps.uf2` generated with the upstream `xous-create-detached-app` and `xous-sign-image` tools.
- ELF, loader, Xous and apps SHA-256 checks in CI: passed.
- All three UF2 files independently re-hashed after artifact download: matched the CI manifest.
- No firmware was flashed by CI.

## Candidate hashes

| Artifact | SHA-256 |
|---|---|
| Welcome ELF | `0a76cb7b5bc6ffd840e3a3a8a2268d0f1b39aa29c981e3b7729338c2c79da239` |
| `loader.uf2` | `e39bb9bb7c9e76cb19e64c5b323b2d34509f8638c4339d789b93879bd26f6437` |
| `xous.uf2` | `d1710691d7b3daece9112f3d9ae567427249d7af6a2474d460ff9744e22afe11` |
| `apps.uf2` | `f1e777521aa8a1bc8adb644c2418b4e78c3e9564c250692778d84bf2b9d23624` |

## Flash safety gate

**Do not flash `loader.uf2` merely because it is present in the candidate.** The CI runner cannot access the owner's known-good local firmware backup, so the build did not compare the candidate loader against that backup. On the Mac, compare the candidate `loader.uf2` hash above with the known-good backup's loader hash. If identical, retain the known-good loader and do not reflash it. If different, stop for review.

Before any device update:
1. Preserve the known-good `loader.uf2`, `xous.uf2`, `apps.uf2` and their checksums.
2. Confirm the board is the already-audited development Dabao and enter the documented Boot1 recovery/update mode.
3. Confirm the exact UF2 transfer mechanism and partition handling from the existing bring-up notebook.
4. Keep Boot0 and Boot1 untouched. Do not run provisioning, lockdown, fuse, IFR or destructive audit commands.
5. Transfer only the required images, one at a time, and wait for each positive completion acknowledgement.
6. Keep the USB console in the image; never flash a single-process Welcome-only image.

## What the first boot should do

Welcome starts as a resident Xous application, reads the Xous version from Ticktimer, builds a read-only Device System Information page, and requests an initial full F7 e-paper refresh. The USB console remains a separate resident application. If BIO/display setup or the first refresh fails, Welcome should remain resident and expose status/retry through its control endpoint; the console should remain usable for diagnosis.

The display uses the current blue V1.5 wiring: PC0/SCK, PC2 bidirectional DIN, PC3/CS1, PB2/DC, PB3/RESET, PB4/BUSY, 3.3 V. The reset idle levels now match the archived MicroPython baseline: SCK low, DIN low, CS high, DC low, RESET high.

## Physical acceptance checklist — still outstanding

- [ ] Boot1 accepts the intended update without touching Boot0/Boot1.
- [ ] Xous boots and USB console REPL remains interactive.
- [ ] Console reports both resident applications.
- [ ] Welcome startup logs appear through the USB log mirror.
- [ ] PB4 BUSY electrical level agrees with the sampled value.
- [ ] BIO FIFO completion tokens arrive without timeout.
- [ ] The panel performs a visible reset and initial full refresh.
- [ ] The landscape 250x122 System Information screen is legible and correctly oriented.
- [ ] Reboot/retry works after a deliberately induced display transport failure.

## Known limitations — do not overclaim

This is a development MVP candidate, not the final trusted multi-client display service. BIO resource management reserves PC0/PC2/PC3, but PB2/PB3/PB4 still lack a central HAL pin lease. The current BIO adapter is write-only; PC2 RAM readback and verification of both controller RAM planes are not implemented. The display has not yet been physically qualified through this Rust/Xous BIO transport. Button navigation and Patrick Hand assets are not part of this first screen. No secure-clean or forensic erasure claim is supported. Do not use this display as a security-critical transaction-approval surface until the trusted display-service architecture, complete pin ownership, readback and physical qualification gates are met.
