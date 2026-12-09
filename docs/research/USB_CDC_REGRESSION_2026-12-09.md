# Required Xous USB development baseline

Owner decision 2026-12-09: retain Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with ONLY libs/bao1x-hal/src/usb/driver.rs restored from its first parent (pre-#1021). Do not silently return to the unmodified driver or upgrade Xous. This is a development workaround pending upstream resolution, not production USB qualification.

## Reproduce

In a dedicated Xous checkout at the pinned revision:

```sh
git restore --source=ce9a96e16^1 -- libs/bao1x-hal/src/usb/driver.rs
git diff --stat
cargo xtask dabao dabao-console --no-timestamp
```

Expected source diff: one driver file, 59 insertions, 62 deletions. Keep the original checkout and rollback artifacts. The tested checkout is ../xous-core-usb-experiment. Do not overwrite it. Build kernel/init with this driver; usb-bao1x is PID 6 in that bundle. Apps-only flashing cannot change this driver. Retain the identical loader; no Boot0/Boot1 changes.

## Physical evidence

Unmodified new driver with Ethereum console: missing initial character (er xous), intermittent truncation, successful commands followed by stall, reproduced with tio 3.9 on macOS at 1000000 baud and Web Serial. Browser lifecycle defects are separate.

Reverted driver with stock console: ver xous, echo hello and eight consecutive long alphanumeric echo commands succeeded. Owner reports normal behaviour restored. Matched stock control, extended testing, Ethereum/Welcome integration and original TX duplication stress test remain pending. Upstream issue submitted manually by owner; issue number not supplied. Related upstream #1017 and #1021.

## Experimental artifact SHA256

- apps.uf2 (stock console): e2ad74b86f4e638873e4a622bd54a474597f37463791f49e90d28f6c2c06e0e3
- loader.uf2: b3ee8e70c35b22b863246755b3ff54c920848de6ed31c3f3c827fd4e7c802566
- xous.uf2: bbc23d670feb021f870a84ece6383be9bc47365fe85f0272942792f127902999

Artifacts are local, not uploaded. Runtime version alone cannot distinguish patched and unpatched kernels. Verify hashes and source before flashing. Use only disposable testnet keys. The revert may reintroduce TX duplication; no production qualification or signing transport integrity claim.

## Build integration

Until build scripts are updated and tested, do not flash kernel artifacts emitted by existing unmodified build paths. For Ethereum apps-only work, use the matching experimental kernel already installed, and verify ABI and rollback before flashing apps. Welcome builds must preserve the USB workaround alongside the console overlay. The current stock-console image does not contain Ethereum or Welcome. Requalify integrated configurations before claiming success.

Build integration update: main now applies the guarded USB baseline in both Welcome and Ethereum build scripts; Ethereum packages the kernel/loader from its patched signer worktree. CI triggers include the patch. Target compilation and physical integration remain unverified; verify generated hashes and ABI before flashing. This supersedes earlier statements that build integration is pending.

## Closure — 2026-12-09
Owner confirmed Ethereum build at BaoBAB 0479776 completed, USB workaround verified, application RRAM boundary passed (368 KiB remaining), and all three hashes checked. Kernel SHA256 bbc23d670feb021f870a84ece6383be9bc47365fe85f0272942792f127902999 and loader SHA256 b3ee8e70c35b22b863246755b3ff54c920848de6ed31c3f3c827fd4e7c802566 match the physically tested workaround; apps SHA256 c46314565a976a2b2e471720e73ea4b0013e9acd5fe0f78469886bd5e2d2c9a9 matches the prior Ethereum image. Owner confirmed apps-only flash and operation successful; individual final test logs not supplied. Close local investigation and resume Ethereum development on this mandatory baseline. Welcome build/physical validation, extended USB integrity and upstream permanent fix remain pending. No production qualification claimed.
