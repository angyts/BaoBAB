# BaoBAB v0.4 — platform and client architecture amendment

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---


**Date:** 2026-12-04. **Status:** agreed design requirements; feasibility not yet verified. This amendment supersedes conflicting v0.3 client, packaging and platform choices below. The December 15 Ethereum prototype remains the immediate deliverable.

## Client: static local-first PWA

Use Vue 3, plain JavaScript, Vite, viem, IndexedDB, locally bundled QR decoding/generation and local audio clips or offline-capable speech. No Django/Python runtime, backend API, RocksDB or native desktop wrapper. Python remains optional for engineering scripts and tests. Cloudflare Pages is primary static HTTPS hosting (client root, npm run build, dist output); IPFS content-addressed releases are an alternative, with pinned availability and trusted publication of CIDs. No Workers or server database. Users visit the site; installation is optional. Service worker caches versioned application assets, not live RPC responses; IndexedDB holds preferences and public data, not private keys or RPC secrets by default. Offline operation depends on retained browser storage. Reviewed releases, pinned dependencies, checksums, restrictive CSP, no runtime CDN or telemetry, explicit update activation outside pending operations. Origin-specific storage and USB permissions apply. Use isolated HTTPS IPFS origins; test gateway compatibility.

Direct Web Serial or WebHID from supported Chromium browsers, with explicit user permission. Validate actual bidirectional Xous application transport before committing implementation; console enumeration alone is insufficient. RPC is optional, configurable and must support browser CORS; validate chain ID. Local Anvil is separately started and optional; test HTTPS-to-local RPC browser restrictions. Offline fixtures and manual fees remain available. Use BigInt/exact integer strings for Ethereum amounts. Preserve all transaction, QR, gas, clear-signing and physical approval requirements below. Browser speech may use remote voices; use bundled audio or verified local voices for offline/privacy mode. Vitest or equivalent for client tests. No mandatory backend; if transport feasibility fails, reassess explicitly.

## Platform: independent applications, one foreground process

Do not compile wallet, games and reader into a single executable. Independently compiled Xous applications with separate address spaces, shared mediated system services and a trusted launcher. One user application active at a time; system services remain resident. Launch, exit, revoke capabilities, cancel requests, reclaim memory and clear sensitive state before switching. No host-initiated launch or automatic switching. Verify actual process creation/termination and isolation APIs on Dabao. Initial detached applications may require a complete apps.uf2 update and reboot; do not claim runtime loading is already supported.

## Trust classes (proposed BaoBAB policy, not existing Xous classes)

- S0: trusted launcher, installer, resource manager and hardware services. Least privilege by role.
- S1: trusted Ethereum, Bitcoin, FIDO2/U2F and password manager applications. Independently compiled and distributed only through authenticated apps.uf2 releases. Application-specific capabilities, no unrestricted RRAM writes.
- S2: all sideloaded non-security applications (games, reader, calculator). Lowest trust and lowest practical scheduling priority; assume malicious even when signed or open source. Zero privileged access, deny by default.

S2 receives only own bounded memory and explicitly mediated nonprivileged display/input/own-storage interfaces as necessary. No direct GPIO, MMIO, peripherals, raw RRAM, privileged IPC, keys, credentials, signing, trusted confirmation indicators, firmware writes, package installation, arbitrary process creation or USB by default. Enforce CPU/memory quotas and trusted termination; priority alone is not isolation. Verify kernel and hardware enforcement, including IPC access and memory clearing. Unsafe Rust is not a sandbox; experimental Xous unsafe-app-loading must not be enabled in security-enabled builds until isolation is demonstrated. If enforcement cannot be established, disable sideloading in those builds.

## Explicit physical activation

Installed, enabled and active are distinct. Only the user physically selecting an enabled security application may activate it. No background security apps, host launch, automatic switching, or authentication prompts in other apps. Launcher and S2 expose no security functionality. Ethereum only signs Ethereum, Bitcoin only Bitcoin, FIDO2 only authenticates while explicitly open, password manager only exposes its own authorised functionality. USB service may remain resident but must reject inactive application requests; dynamic interface enumeration optional if supported. Each operation requires appropriate physical authorisation. Exit cancels pending operations, revokes access, clears sensitive working memory and terminates the process. Already emitted signatures cannot be revoked.

## Trusted packages and mutable storage

Users should not compile Rust to install security features. Publish reviewed precompiled authenticated apps.uf2 bundles, initially one bundle if it fits; optional minimal/crypto/identity profiles later. Runtime enable/disable must enforce launch and service access, not merely hide icons; disabled code still occupies storage. Removing code requires authenticated image update. Actual signing authority and compatibility with Boot1 must be verified; developer-key builds are not production security. Separate protected credentials from executable updates; validate keystore and secret-erasure policy before persistent credentials. Never promise updates preserve keys until verified.

Fixed security boundaries, dynamic allocation inside the reserved untrusted storage pool, dynamic working RAM for one active application. Reserve pool outside signed immutable image contents or use explicitly authenticated mutable storage support. No arbitrary patching of apps.uf2 or direct host memory writes. Trusted installer alone may write authorised pool; hardware/kernel enforcement and exact partition sizes must be verified. Use existing storage mechanisms if suitable, bounded allocation, metadata integrity, interrupted-install recovery and resource quotas. SD optional later, not required; storage is not RAM. No fixed per-app slots required. Measure actual compiled sizes and peak RAM before promising capacity.

PWA catalogue on Cloudflare Pages/IPFS may list versions, compatibility, hashes, publisher signatures and permissions. Package import requests install/remove/list, never raw address writes. Verify bounded package format, signature/provenance, ABI, sizes and policy; physical installation approval. Signature does not confer privileged trust. Trusted display/input ownership, reserved nonspoofable security indicator and trusted exit action; clear stale e-ink and button events on switch. Enforce write-or-execute where supported. Test hostile applications attempting memory reads, protected writes, privileged IPC, signing, UI spoofing, resource exhaustion, termination resistance and stale capabilities. Fail closed.

## Delivery scope

Hackathon: Ethereum as first independent trusted app, browser USB feasibility, secure Sepolia signing, local-first client and tests. Launcher and detached builds only if feasible without sacrificing testing. Future: multiple trusted apps, reserved storage, verified sandbox, sideloading, public catalogue and SDK. No runtime sideloading or production key custody claims until validated. Original UI remains developer-designed. No hardware changes required now. Existing research and component tests preserved.

---

# Previous v0.3 specification (retained for detailed requirements; conflicting architecture superseded above)

# BaoBAB application and system specification — v0.3

**Date:** 2026-12-03. **Target:** 2026-12-15. **Status:** agreed direction; implementation and hardware validation pending.

## 1. Product and principles

BaoBAB is an experimental defensive Ethereum hardware signer: the hardware wallet that argues with you before you lose your crypto. Beautiful and intuitive out of the box, local-first, open-source-first, auditable, simple, testable and understandable by its developer. Disposable Sepolia keys only; no real funds or production security claims.

Build our own application and original UI in this repository. Selectively adapt useful features from existing open-source wallets rather than fork an entire wallet. Reuse established cryptographic and encoding libraries; never invent cryptographic primitives. Preserve existing hardware experiments. Prefer synchronous functions, ordinary modules and minimal dependencies; avoid speculative abstractions.

## 2. Architecture

```mermaid
flowchart TD
 V[Local Vue 3 UI] -->|Same-origin JSON| P[Django / Python]
 P --> R[Optional configurable RPC]
 P --> A[Anvil simulation]
 P --> S[Local speech]
 P <-->|Bounded USB protocol| D[Rust / Xous device]
 D --> E[Independent decode and policy]
 E --> U[E-ink review and physical controls]
 U --> K[Disposable testnet signer]
 D --> H[Haptics]
```

Two applications, one protocol. Host is untrusted; the device independently parses the exact bytes, computes the hash, displays critical fields and requires fresh physical approval. Host simulation, ENS, token metadata and speech are advisory. Use one Rust crate initially with hardware-independent modules testable on Mac; reuse existing Xous and drivers. No bootloader/kernel changes unless a demonstrated blocker requires them; never change Boot0.

## 3. Stack and layout

Python, Django, Vue 3 locally bundled, plain CSS, Fetch API, Django JsonResponse, web3.py, eth-account, Anvil, pyserial if validated, macOS say initially, pytest, Cargo test. Rust signing candidate k256 or existing compatible signer; evaluate minimal Alloy crates. No mandatory database, authentication, DRF, FastAPI, Docker, Electron, separate frontend server, router, state framework or cloud services. Prefer no frontend build step unless needed for CSP.

```text
client/
  manage.py
  baobab/                 # Django settings and URLs
  wallet/                 # views, ethereum, networks, gas, clear_signing,
                          # simulation, risk, device, voice, config
  templates/index.html
  static/vendor/          # pinned Vue, QR decoder, licences
  static/app.js
  static/style.css
  tests/
firmware/
  Cargo.toml
  Cargo.lock
  src/                    # main, lib, protocol, transaction, policy,
                          # signer, state, display, buttons, haptic
fixtures/
component-tests/
hardware/
docs/
```

Create modules only as needed. Single active review; serialize USB access. Short synchronous operations; one worker and status polling if needed for long operations. Prevent Django autoreload from duplicating device workers.

## 4. Product design and client

Developer owns visual design and mockups; no prescribed tab layout, colours, typography or character design. Implement backend independently of UI. Progressive disclosure of gas, calldata, logs and RPC settings. Beautiful empty states, clear errors, coherent hardware/software personality, accessible rejection and explicit signing/broadcast separation.

Functional screens/states: welcome/connect, wallet balance and public address, receive QR, transaction composer, clear signing, simulation, warnings, hardware review, result, settings, diagnostics. These need not be separate pages. Show device/protocol version, network, connectivity and signing capability. Never claim signed until signature independently verified.

Provisional same-origin API: status, device connect/disconnect/status, config get/update (redacted), transaction prepare/simulate/review/status/cancel/broadcast. Consolidate as appropriate. No remote approval endpoint.

## 5. Recipient input and receiving

Accept typed/pasted Ethereum addresses, uploaded QR images and live camera scanning. Use locally bundled jsQR or equivalent open-source decoder for both image and camera; browser File API/canvas/getUserMedia, no audio permission, no cloud image processing. Request camera only on explicit action; stop tracks on success, cancel, navigation and error. Bound image size and decoded text. Provide paste fallback if permission denied or unsupported.

Validate 20-byte addresses and EIP-55 mixed-case checksums on client and backend; independently decode address on device. Support plain addresses and a narrow EIP-681 native-payment URI subset with optional chain ID and exact integer Wei amount; reject unsupported parameters, ambiguous encodings and arbitrary URLs. Never navigate, switch networks, sign or broadcast automatically from a QR. Show imported fields for review. ENS optional via configured RPC; label resolution advisory. Generate receiving-address QR locally from device public address, with copy option; distinguish network context.

## 6. Networks, RPC and modes

Local JSON network registry: name, chain ID, native currency, decimals, testnet flag, fee model, optional explorer and RPC configuration. Development defaults: include testnets=true, active chain=Sepolia (11155111), debug logging=true, RPC unconfigured, automatic gas, speech enabled, automatic broadcast=false. Network switching and testnet visibility toggle required; hiding current testnet clears selection or requires explicit replacement. Switching invalidates pending reviews, prepared transactions, simulations and estimates; cancel device request first.

Initial registry: Sepolia and Ethereum mainnet (1); local Anvil (31337) for simulation/testing. Additional networks such as Base, Arbitrum and OP may be listed as unsupported until validated. Firmware signing allowlist remains Sepolia only regardless of client settings. Layer-2 additional fees and multi-network signing deferred.

RPC provider optional and user-selectable later. Standard JSON-RPC, no provider SDK, paid account, hardcoded endpoint or automatic fallback. Per-network configuration via environment or local file/settings; environment overrides local file. Never expose credentials in responses/logs; exclude local secrets from Git and restrict permissions. Validate URL, use bounded timeouts, verify eth_chainId before operations. Inform users RPC providers can see queries. No silent external calls. Mainnet read-only/fork simulation, never mainnet signing or broadcast. Offline fixtures/recorded reports clearly labelled; local Anvil optional; physical review works without internet. Mock device clearly identified, never represented as hardware signing.

## 7. Transactions and clear signing

Initial EIP-1559 type-2 envelope: chain ID, nonce, priority fee, max fee, gas limit, destination, value, calldata, access list (empty only initially). Canonical bounded RLP, exact field count, checked integer ranges, 20-byte destination, reject trailing bytes and malformed/noncanonical encodings. Reject deployment, unknown calls, arbitrary hash signing, personal messages, EIP-712, NFTs, multicall, unsupported envelopes and access lists. No blind signing.

P0 native ETH transfer (empty calldata). ERC-20 transfer (0xa9059cbb) and approve (0x095ea7b3), including zero allowance revocation and maximum uint256 unlimited approval, are MVP targets subject to time. Require exact ABI length, canonical address padding and zero native value for supported token calls. Decode contract, recipient/spender and raw uint256 amount. Selector does not establish contract semantics; token names, decimals and labels are advisory unless independently established. Display raw amount and full contract/address; never misrepresent unknown token behaviour. ERC-7730 descriptor support is a future extension requiring trusted provenance and validation, not arbitrary host metadata.

Device displays network, operation, full recipient/spender and contract where relevant, amount/allowance, maximum execution fee and relevant warnings. Pagination allowed; approval only after required pages presented. Host structured claims, if supplied, must match comparable independently decoded fields; free-text advice cannot override facts. Unknown calls may be inspected on host but not signed.

## 8. Gas and nonce

Python obtains pending nonce (eth_getTransactionCount), balance, eth_estimateGas, latest block base fee, eth_feeHistory and eth_maxPriorityFeePerGas where available. Automatic default heuristic: maxFeePerGas = 2 * baseFee + suggested priority fee; gas limit = estimate with documented optional 20% buffer for contract calls. Heuristics not guarantees. Handle unavailable RPC methods explicitly; no fabricated live estimates. Advanced manual gas limit, max fee, priority fee and optional nonce override; offline fixtures supply explicit values.

Use integer Wei throughout, exact decimal conversion at UI boundary; serialize large integers as strings, not JS Number. Estimated execution fee = estimated gas used * min(maxFeePerGas, baseFee + priorityFee). Maximum execution fee = gasLimit * maxFeePerGas. Maximum native debit = value + maximum execution fee. Actual cost from receipt gasUsed * effectiveGasPrice. Unused gas not charged; estimate may change; max fee below current base fee may prevent inclusion. Reject priority fee above max fee, invalid gas or overflow; check balance and warn/block on insufficient funds. Warn for excessive fees and fee greater than nonzero ETH transfer amount. Token fees paid in native currency. L2 additional fees not covered by this model; do not claim total fee support for those networks.

Device independently calculates maximum fee and total native debit with checked arithmetic; no RPC required. Host estimated fee advisory. Changes to nonce, gas, amount, network or any signed field invalidate simulation and approval. Repricing requires fresh review and signature. No automatic replacement/broadcast.

## 9. Simulation and risk

Anvil local chain or fork, isolated from live broadcast RPC. Never send simulation transactions to live network. Disclose impersonation, artificial balances/state, chain and block context. Report success/revert, gas, observable balance and allowance changes, traces when available; bind report to exact payload and sender/context. Mark stale on changes. Recorded reports clearly labelled. Simulation predicts a snapshot, not future execution.

Deterministic warnings with stable rule ID, severity, title, explanation and relevant field: unlimited approval, large amount/allowance, unknown recipient, high fee, unavailable simulation, revert, unsupported calldata, wrong chain, malformed payload and mismatched claims. Block malformed/unsupported/wrong-chain; client blocks known reverts by default. Device independently enforces rules derivable from bytes. No AI requirement. Lack of warnings is not safety guarantee.

## 10. USB protocol

Validate application-level Xous USB early; existing Boot1/console serial is not proof. Prefer existing transport (serial or proven HID) over new stack. One active request. Versioned bounded length-delimited messages with type, request ID, length, timeout; optional checksum for corruption only. Final framing and limits after proof of concept. Debug text framing only for early non-signing tests.

Messages: HELLO/HELLO_RESPONSE, GET_STATUS/STATUS, GET_ADDRESS/ADDRESS, REVIEW_TRANSACTION/REVIEW_STATUS, CANCEL, REJECTED, SIGNATURE, ERROR. No APPROVE from host. Review carries exact unsigned bytes, optional structured advisory fields and expected hash; device computes hash and checks supplied hash. Signature response carries request ID, hash, r/s and recovery parity. Reject oversized/truncated/unknown/stale messages, unexpected review requests; reset pending state on disconnect/timeout. Logs must not corrupt framing.

## 11. Firmware and signing

Explicit states BOOTING, IDLE, VALIDATING, REVIEWING, AWAITING_APPROVAL, SIGNING, COMPLETED, REJECTED, ERROR. Immutable payload/hash bound to single request and fresh physical confirmation. Require release/new press after review; ambiguous or ghosted input cannot approve. Cancel, timeout (proposed 120 seconds), reset, disconnect before signing or display failure prevents signature. After signature exists it cannot be revoked; report uncertain delivery honestly.

ECDSA secp256k1, Keccak-256 (not SHA3-256), EIP-1559 signing hash, low-s and correct recovery parity. Use established library; test Xous compatibility, memory and signing early. Prefer on-device CSPRNG-generated ephemeral disposable key; no persistent secret storage until validated. Public deterministic fixture key only for explicitly labelled tests. Never export secrets. Host independently recovers expected address and verifies exact hash/signature before constructing signed envelope. Explicit separate broadcast to verified Sepolia endpoint only. No generic signing interface.

Safe Rust, Result/Option, checked arithmetic, bounded buffers, no unchecked indexing or unwrap on untrusted input. Unsafe confined to documented hardware boundaries. Avoid async and complex generics unless needed. Learn ownership, borrowing, slices, enums, pattern matching, modules, Cargo and testing through implementation (45–60 min/day suggested).

## 12. Hardware and personality

Dabao, Waveshare 2.13-inch e-paper, five-way joystick, tactile buttons, DRV2605L motor, perfboard and USB-C. Button matrix final assembly task; freeze wiring after combined validation. Preserve working display/haptic drivers and documented pin allocation; verify startup pin states, shared buses, voltage, power and stability. No new unverified pin assignments.

E-ink authoritative; bounded busy timeout, full/partial refresh as validated, no signing on failed display. Full addresses via pagination; review all required pages. Simple local monochrome expressions supplement facts, never imply safety. Debounce, held-button release, simultaneous press and matrix ghosting tests. Bounded haptic patterns for warnings and results; independently trigger critical device warnings.

Audio on Mac via subprocess argument list and bounded known templates; no shell interpolation or cloud speech. macOS say is optional proprietary exception; replaceable with eSpeak NG/Piper after licence review. On-device I2S/MAX98357A deferred and inactive; preserve research. No battery, wireless, custom PCB or enclosure requirement.

## 13. Security and open-source policy

Localhost bind 127.0.0.1; restrict allowed hosts, retain CSRF, same-origin fetch, no unnecessary CORS, no untrusted HTML/v-html. No runtime CDN, telemetry, external fonts or mandatory accounts. Pin Vue/QR assets locally with source, version, SHA-256 and licence notices. Restrictive CSP; use render functions or local precompilation if runtime compiler needs unsafe-eval. Pin Python/Rust dependencies, Cargo.lock, Anvil and Xous revision; review transitive licences and provenance. Prefer permissive licences; Apache-2.0 for original code proposed, not yet adopted.

Debug option separate from Django DEBUG; default on for development, off for normal release. Python logging and Xous log infrastructure. Log levels, request IDs, message types/lengths, state transitions, gas, timing, display/button/haptic errors, signing status and memory where available. Bounded logs, optional redacted export. Never log keys, seeds, RPC credentials or sensitive raw payloads by default. Debug never bypasses policy, approval or validation.

## 14. Selective upstream reuse

Our own implementation and original UI remain the foundation. Investigate and selectively adapt useful features, not wholesale forks. Prefer dependencies for established primitives. Candidate references (compatibility, source and licence to verify before copying):

| Project | Candidate feature |
|---|---|
| [Universal Ethereum Signer](https://github.com/ethereum/ethereum-app) | Xous signing core, Ethereum encoding and crypto integration |
| [RailBao](https://ethglobal.com/showcase/railbao-1gz22) | Dabao USB/HID and signing integration; locate source and licence |
| [BitBox02](https://github.com/BitBoxSwiss/bitbox02-firmware) | Rust firmware review, fees, approval and simulator tests |
| [Trezor](https://github.com/trezor/trezor-firmware) | Python device client, transaction fixtures, negative tests; mixed licences |
| [MyEtherWallet](https://github.com/MyEtherWallet/MyEtherWallet) | Vue wallet functionality, QR, network and gas handling |
| [Rabby](https://github.com/RabbyHub/Rabby) | Defensive previews and risk UX; distinguish local vs external services |
| [Alloy](https://github.com/alloy-rs/alloy) | Minimal Ethereum types/encoding crates |
| [RustCrypto](https://github.com/RustCrypto/elliptic-curves) | k256 candidate |
| [eth-account](https://github.com/ethereum/eth-account), [web3.py](https://github.com/ethereum/web3.py) | Python encoding, recovery and RPC |
| [Ethereum execution specs](https://github.com/ethereum/execution-specs) | Protocol reference and test vectors |

Timebox investigation to one day. Record upstream commit, exact files/features, licence, notices, modifications, dependency footprint, compatibility and tests. Do not copy unlicensed or incompatible code. A working upstream demo is not an audit or proof of compatibility. Test selected features on current Xous build; preserve attribution. No fork or dependency selection is final yet.

## 15. Tests and acceptance

Shared fixtures contain exact unsigned bytes, expected fields/hash, policy, warnings and signature expectations. Python pytest and host Cargo tests for parsing, canonical encoding, chain ID, ABI, integer overflow, gas, risk, RPC, endpoints, signature recovery, state transitions and broadcast restrictions. Minimal mock transport for client testing, visibly simulated. At least 1,000 reproducibly seeded simulated cycles and malformed/truncated/oversized messages. Test stale IDs, changed payload, held button, duplicate approval, cancellation, disconnect/reset, timeout, display failure and no remote approval.

Hardware: cold boot, bidirectional USB, e-ink, joystick/buttons, haptics, combined power, repeated reviews/connects and 30-minute soak. Record observed results separately from expected. QR tests for malformed URI, wrong network, checksum, large images, camera denied and cleanup. Network switching cancels review; debug redaction and offline/no-CDN tests.

End-to-end: valid Sepolia ETH signature independently verified; unlimited approval warning and rejection; dishonest structured host claim rejected; mainnet and unknown calls rejected; physical rejection produces no signature; interrupted review requires new approval; offline physical demo; explicit optional broadcast. Reproducible Baochip-specific Xous isolation experiment if time permits; no production security claims.

## 16. Schedule and scope

Dec 3–4: finish buttons, freeze hardware, prove USB and secp256k1, timeboxed upstream research. First vertical slice: Python test request -> Rust -> display -> Mac speech -> physical button -> response; no signing.
Dec 5–7: firmware parsing, policy, review, signing and tests.
Dec 8–9: Django/Vue client, RPC, simulation, risk, gas, QR and integration.
Dec 10: personality, design integration and feature freeze.
Dec 11–13: regression, hardware and failure testing, fixes.
Dec 14: clean installation, documentation, licences, video.
Dec 15: smoke test, submission and contingency.

P0: secure native signing, USB, clear review, network/testnet controls, optional RPC, automatic gas, diagnostics, offline operation, physical rejection and tests. ERC-20 transfer/approval, QR upload/camera and receive QR are MVP targets; prioritize after core path. P1 manual fees/nonce, explorer links, raw inspector, signed transaction export and log export. Cut cosmetics, advanced traces, extra networks/token operations and live broadcast first if behind. Never cut security checks. If signing cannot be safely completed, disclose non-signing prototype; never fake hardware signing.

Deferred: mainnet/multi-network signing, ERC-7730, AI, arbitrary DeFi, production key custody/recovery, Bitcoin/Lightning, MetaMask/WalletConnect, battery, wireless, packaging and cloud.

## 17. Open questions and definition of done

Validate actual Xous revision, USB application interface/framing, crypto library and random source, memory budget, final button pins, combined power, refresh, CSP and isolation experiment. No claims of completed implementation. Done means stable hardware, local client, optional RPC, offline mode, independently decoded and displayed transactions, enforced Sepolia policy, reliable physical approval/rejection, independently verified signatures, warnings, mandatory tests, reproducible installation and documented limitations. Record actual implemented vs deferred features.

## Appendix: original v0.1 requirements

Preserved in Git history. The revised specification supersedes the original schedule and on-device audio requirement.
