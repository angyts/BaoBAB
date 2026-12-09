# Xous migration and physical UAT — 2026-12-09 (SGT)

## Outcome
Owner-confirmed Ethereum diagnostic firmware runs on Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 (runtime ver: v0.10.2-238-gce9a96e16). All three applications compiled. Welcome/System physical regression explicitly deferred by owner; full original Phase A acceptance is therefore not complete, but Ethereum work may proceed. Keep Ethereum image installed. No wallet storage implementation yet.

## Source and rollback
- Pre-migration checkpoint: 6bb750ce6d0986bde542930120c4172a946d4201.
- Previous Xous: bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9.
- New Xous: ce9a96e16c18aaff69a3a17635c177c3e4026df6, dev tip at lookup, USB CDC TX duplication fix.
- Owner directed migration on main; unused migration branch left untouched.
- Manifest commits: 3fa3db47, f7ca440a, 38446d6f. Build scripts: 2bf3df0, d7a594e. Console patches: 54f3409, e012482. CI: 91b54d3.
- Latest observed main before this record: 09569c934863320088f55fbf4915eaf3f2321950.
- API generation: xous 0.9.71, IPC 0.10.12, names 0.9.73, ticktimer 0.9.72, log 0.1.71 (manifest versions).
- Owner reports old firmware backed up; new backups under ~/Documents/Code/firmware-backups/xous-ce9a96e/{ethereum,welcome}. Old backup xous-epaper-v5.
- Separate checkout ../xous-core-ce9a96e; preserve old checkout. Commands: cargo xtask install-toolkit; cargo xtask dabao dabao-console --no-timestamp; bash firmware/apps/ethereum/build-clean.sh; bash firmware/apps/welcome-device/build-clean.sh.
- Exact compiler version and resolved dependency graph not captured in this session; CI sysroot pin still needs verification. Upstream utralib/build.rs published-source mismatch warning observed during stock build; not fatal.

## Owner-provided build evidence
Ethereum build source 0c5c643c98301b5b2e25098088675e3cee4d1cd0; Welcome build source 2253a89c4099ec679bfc90562df44dd95521bed7. Ethereum image has console and Ethereum; Welcome image has console, Welcome and System. These are separate configurations, not a four-process integrated image. Both compiled and hash checks passed. Welcome A–E diagnostic image and inventory checks passed. Ethereum console 300172 bytes, app 208972 bytes; application boundary check 2019 blocks, 368 KiB remaining.

| Image | SHA256 |
|---|---|
| loader (both) | b3ee8e70c35b22b863246755b3ff54c920848de6ed31c3f3c827fd4e7c802566 |
| kernel (both) | 620626dd280399243041356bc7eb0ed2d8888c7bf21ca84bafe71a78097fed62 |
| Ethereum apps | c46314565a976a2b2e471720e73ea4b0013e9acd5fe0f78469886bd5e2d2c9a9 |
| Welcome apps | 6b3118368b9e14f53c59ef9f4df0f3d3b386136327e2c9f90398fa44528e6a01 |

Ethereum UF2 structural inspection (exclusive ends):
- loader 0x60060000–0x6007d900, 242176 file bytes.
- kernel 0x6009fd00–0x601c2000, 2377216 file bytes.
- apps 0x602ffd00–0x6037e000, 1033728 file bytes.
No overlap; application range below crypto data slots. Matching loader/kernel hashes across configurations.

## Physical flash and UAT
Pre-flash Boot1 audit: Dabao A0, primary partition, v0.10.0-61-g5397e1b48, developer mode, next stage dev key 3/3 at 0x60060000, receipts and anti-rollback OK. Security minimum not met (development device). No Boot0/Boot1 update, fuse, lockdown or OWC operations requested or reported. Post-flash counter audit not performed. Owner used serial UF2 workflow; candidate loader/kernel/apps booted successfully. For future apps-only updates use matching kernel/loader and uf2send.py from ../xous-core-ce9a96e/bao1x-boot, -p /dev/cu.usbmodemHKCZN01 (verify port).
- ver xous: v0.10.2-238-gce9a96e16.
- eth ping: pong.
- eth trng: 8 replies, 64 bytes requested/discarded, OK.
- eth trng test: 32768 bytes in 668 ms, ~47.9 KiB/s; max IPC 5 ms, repeats/extreme zero, suspicious=false. Functional smoke test only, not entropy certification.
- Batch elapsed ms: 164,168,168,168; ones/65536: 32625,32827,32795,32883.
- eth crypto test: Keccak vector pass, 0 ms (timer resolution); curve/address/signature roundtrip pass, 107 ms (previous 106 ms). Existing software baseline, not SCE qualification.
- Owner subsequently confirmed all working after requested buttons/screen/menu tests; individual logs not supplied.
- USB initially unstable: browser InvalidStateError port already open; later NetworkError device lost. Reconnected and subsequent tests passed. Root cause unverified; track separately.
- Welcome/System physical UAT deferred at owner request, not failed or passed.

## Next session
Read docs/design/XOUS_UPGRADE_AND_WALLET_STORAGE_SPEC.md. Proceed with Phase B harmless application-slot qualification, verify live Keystore, slot allocation/collisions and caller access, persistence and invalid indexes. Then Phase C AES-KWP domain/access/integrity qualification. No real entropy until confidentiality demonstrated; RAM-only fallback. No raw RRAM, custom crypto, OWC or boot trust changes. Preserve separate Ethereum IPC and physical approval; Sepolia disposable keys only. SCE research is separate; coordinate before changes. Remaining migration housekeeping: audit old active pins, resolved lockfiles, CI compiler/sysroot, and eventual Welcome/System physical regression and integrated image qualification.
