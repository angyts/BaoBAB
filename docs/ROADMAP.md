# Roadmap — Baochip hackathon 2026

## Tile menu visual direction

Use large near-square monochrome tiles with approximately 48x48 one-bit icons and readable labels on the 250x122 landscape panel. Three tiles per page where practical; two for wallet submenus. Thick irregular selection outline, small page indicators, UL/left and UR/right navigation, SELECT to enter. Ethereum home: Wallet, Receive, Connect, Settings, Exit. Wallet submenu: Create/Restore when absent; My wallet/Wipe when present. Disabled operations must be visibly unavailable. Keep destructive and signing screens explicit and serious. Use simple replaceable bitmap assets, deliberately rough human-drawn lines and imperfect shapes; avoid polished AI-like illustration, gradients and decorative detail. Owner will replace or edit artwork later. Reuse a single tile renderer and update changed regions within existing refresh policy. This is a design requirement, not implemented firmware.

## Device interaction specification — owner direction, 12 December

Welcome is an interactive hand-drawn elephant/tree playground and informal nine-button test. Proposed actions: up trunk, down sit, left/right walk, SELECT fruit, UL ears, UR trumpet, LL tail, LR jump. Preserve original PSD aesthetic. UL+UR continuous one-second hold opens apps only from Welcome; suppress individual actions for recognized chord and require neutral release before next screen accepts input. No signing gesture carryover.

After 180 seconds without meaningful motion or button input, draw sleeping mascot once, stop animation and use supported display sleep. Wake on pickup or button; use qualified MPU6050 path, hysteresis and bounded polling/interrupt if supported. If unavailable, implement explicit motion-event placeholder and button fallback; do not claim motion qualification. Motion never activates wallet or approves signing. Preserve display refresh policy and existing BIO scanner.

Apps screen initially contains only Ethereum, with hand-drawn monochrome logo. Physical SELECT enters. Ethereum menu: Wallet (create/restore if absent; information/wipe if present), Receive, Connect (companion signing-ready), Settings, Exit. Disable unavailable operations; reuse existing typed wallet functions and secure wipe workflow. UL/left back, UR/right forward, up/down selection, SELECT open; existing transaction review gestures unchanged. Reject host signing outside explicitly activated wallet; no stale input or pending request across exit. No animation during trusted review. Use fixed-size assets and event-driven updates. Owner may implement clearly documented placeholders for unqualified motion/art integration.


## Active integration roadmap — 12 December 2026 SGT

Owner clarification: legacy welcome-device and system-device executables are obsolete for the current product. Retain their drivers, portable implementations, tests and historical evidence until migrated. Do not revive their three-process image. The working console + Ethereum image is the integration baseline.

- [ ] P0 Application orchestration: audit current Ethereum IPC dispatch and hardware ownership; introduce host-testable foreground state machine; boot into BaoBAB; physical launcher and explicit wallet entry/exit. Both console and UI use shared typed operations, not shell command emulation. Reject signing outside active wallet, clear stale requests/gestures on transitions, require fresh physical authorization, preserve trusted review and cancellation. No browser activation. Keep console recovery and pinned USB baseline.
- [ ] P0 Branding: preserve original hand-drawn artwork in artwork/ (commit e07fd0f: baobab-fruit.psd, baobab-long.psd, boobab.psd, elephant.psd). Elephant mascot and tree/fruit playground are the proposed direction. Inspect actual layers before export; use bounded monochrome sprites, event-driven regional updates, existing refresh policy; no animation during wallet review.
- [ ] P1 Feedback: reuse qualified DRV2605L and MPU6050 implementations after auditing actual ownership and pinned APIs. Nonblocking bounded haptic requests; pickup detection with hysteresis and button fallback; no motion-based wallet activation or approval.
- [ ] P2 Audio: verify PAM8302A analogue source, pin routing, supply/current and speaker rating before wiring; browser speech remains fallback.
- [ ] P0 Qualification: host state/authorization tests, target build, two-process inventory, RRAM bounds, hashes and installed ABI/rollback check. Batch before flash. Physical cold boot, launcher, wallet create/restore/receive, signing and exit, rejection outside wallet, existing ETH/ERC20/approval/swap UAT, revoke retest and educational blind-signing demo. Fresh disposable hardware-generated testnet wallet; no production security claim. Record limitations, licences, build instructions and video.
- [ ] Cleanup after migration: retire legacy executables/build scripts only after useful drivers/tests are preserved and active replacements verified. No deletion during initial integration.

First source batch: inspect current Ethereum main/dispatch and input/display modules; add foreground state and physical routing without changing crypto, storage, BIO scanner or kernel. No intermediate flash. A shared process is a temporary trusted-code architecture, not isolation of untrusted third-party apps.

---


## December 12, 2026 SGT — Ethereum contract MVP and device integration handoff

Owner physical UAT: 8/10 passed; native ETH regression, ERC-20 regression, exact approval, unlimited approval, continuous-hold rejection, cancellation, Uniswap swap and honeypot probe. Revocation pending retest; browser button added in f1a4a0e. Blind signing is educational browser decoding only; unsupported hardware calldata remains disabled. No production security qualification.

Evidence (owner logs, not independently queried): ETH nonce 10 signed/submitted 0x98e2522da64946b585095261ac0385fff9d14ee300dd57dfd05b3217971d3dae (receipt absent in supplied excerpt); USDC nonce 11 receipt success 0x99d650d0e0354a05dbe9a442060db8cf80daddf5f2228485c97e6c2daf1f976f; exact approval 0.1 USDC nonce 12 receipt success 0xafd5e4394cc8560a0670cc2295d0df62860a4b1c6798da941af5e144282618aa; unlimited nonce 13 receipt success 0xc3849acda26344cd24934fff479f17169a4b76498e8f2a4d8cf2187b469d72cd; swap 0.1 USDC to WETH nonce 14 fee tier 500 receipt success 0x63c93bddc5e1dedcd396c4823265989c782c820fb1d893b27afa9fa2863e33f7. Hardware log shows chord 060, then neutral 000, then fresh 060 before unlimited signature. First USDC receipt 0xe4b65d71f1fd646a2829da4502bd67a15c79f5d6f606afd87a15264b2170c1cc; custom 100 DEMO receipt 0xc19e765f96bc8696310051ab56d324ee32b6d80a1ffa3781709915630801acbb.

Implementation: fixed big-endian requests 92 native /128 transfer /144 approval /188 swap bytes; firmware reconstructs canonical EIP-1559 calldata, no arbitrary hash signing. Approval uint256; transfer/swap amounts uint128. Swap restricted to official Sepolia SwapRouter02 0x3bFA4769FB09eefC5a80d6E87c3B9C650f7Ae48E, exactInputSingle, zero attached ETH and price limit, positive minimum output. Browser viem simulation, exact signed field/calldata/signer verification, automatic broadcast. Quote expiry host-only, no on-chain deadline. Contract registry chain+address, issuer and user provenance; Uniswap list import still pending. Custom token metadata untrusted; unknown token hardware raw units. Browser educational guardian is not universal scam detection; compromised DEX and CoW Swap/EIP-712 deferred. Revocation UI fix untested. Latest flashed build reported successful; exact hashes, RRAM and final test counts not supplied. Regression test corrected e2d0c52 after approvals became supported.

Sepolia fixtures: DEMO 0x272FB1A4C5a6429d02cdf8d493A1a915093522C9 (6 decimals); HoneypotSimulation 0x54F3fc502307c1B87267D8c6859C6e7100258e18. Owner reports source verification succeeded; compiler 0.8.39. Honeypot read-only buy succeeds/sell reverts, synthetic price/liquidity, no actual trading or custody. Foundry/OpenZeppelin local setup; verify dependency commits are pushed. Disposable wallet 0x6d70fb72bAA97FA8a06aC67881e801ea9c6FB222 was imported into Foundry; not hardware-only. Reset and generate fresh device-only test wallet for final demo; fund with test assets only.

Next phase (owner direction): boot directly into branded BaoBAB launcher, cute e-paper baobab tree animation/welcome minigame, physical menu and explicit Ethereum app activation. Inspect existing welcome/system architecture and pinned HAL first; coordinate single display/input ownership, retain console recovery in development image, no animation during trusted review. Nonsecurity apps least privilege. Accelerometer pickup activation with button fallback, then nonblocking haptics via existing hooks, then PAM8302A analog amplifier if feasible (not I2S decoder; validate actual pins, supply, motor/speaker ratings). Browser speech fallback. Owner will polish wallet UX at end. Preserve BIO scanner, crypto/storage and working build cache. UL/left prev, UR/right next, hold SELECT 2s cancel, UL+UR 1s authorize; unlimited two fresh holds with release. No speculative pin changes or irreversible provisioning. Owner declined additional backup step; record actual build inventory/checksums when available. Batch implementation and tests before flash. See existing engineering guidelines and hardware lessons. Final submission documentation, licences, reproducible build, video and limitations remain open.

---

Target submission: **December 15, 2026** (repository, demonstration video, write-up).

## Nov 5–10: Foundation
- [ ] Verify Dabao toolchain, Xous build and USB console.
- [ ] Start Anvil with mainnet fork from user-owned RPC; ensure no broadcast.
- [ ] Generate transaction fixtures and first deterministic risk report.

## Nov 11–18: Desktop simulation
- [ ] ETH transfer and ERC-20 approve/transfer parsing.
- [ ] Detect max allowance, wrong chain, unsupported calls and misleading descriptions.
- [ ] Record block context and simulation limitations.

## Nov 19–29: Device signing boundary
- [ ] Define versioned USB protocol.
- [ ] Implement strict Sepolia-only payload verification.
- [ ] Demonstrate approval/rejection and independently checked disposable-key signature.
- [ ] Evaluate reuse of existing open-source Xous Ethereum signer work.

## Nov 30–Dec 7: Physical personality
- [ ] E-ink + joystick/buttons.
- [ ] Haptic driver + 1027 motor.
- [ ] BIO I²S audio proof of concept + MAX98357A + speaker.
- [ ] Power-rail validation and conservative playback cap.

## Dec 8–12: Silicon demonstration and hardening
- [ ] Reproducible Xous/MMU or BIO experiment with measured results.
- [ ] Negative security tests, failure-mode handling and integration demo.

## Dec 13–15: Submit
- [ ] Clean build instructions, dependency licences and attribution.
- [ ] Video and write-up showing live board behaviour.
- [ ] Publish actual implemented-versus-planned status.

## After hackathon
Custom PCB, battery, enclosure, Bitcoin/Lightning and optional AI.

## December 11 status checkpoint (Singapore)
See [Ethereum handoff](ETHEREUM-2026-12-11-HANDOFF.md) for evidence and limitations. Original dated checklist above is retained as planning history, not a current status assertion.

### Demonstrated
- Xous build, USB console, BIO display and button scanner; resource allocation documented.
- BIP39 restoration, wrapped persistent wallet storage, receive QR, balance, contacts and spoken review.
- Physical approval, native EIP-1559 signing, independent browser verification, automatic broadcast and successful Sepolia receipt.

### December 12 target: functional demo freeze
- [ ] Archive working artifacts and hashes; rerun Rust/browser tests, production build and RRAM validation.
- [ ] Verify navigation, cancellation, nonce override, review expiry, offline retry and duplicate submission handling on Sepolia.
- [ ] Verify physical audio/haptic proof or explicitly label browser speech and firmware placeholders in demo.
- [ ] Review existing risk simulation implementation and demonstrate supported scope; unsupported contract calls must not be presented as supported.
- [ ] Capture reproducible BIO/crypto measurements and document SCE/PKE blocker.

### December 13–15: submission
- [ ] Reproducible instructions, dependency licences, attribution, video and write-up.
- [ ] Explicitly distinguish experimental native ETH MVP from production wallet; no real funds or unsupported ERC-20 claims.

### Deferred unless time permits
USD fee quote, final authorization back navigation, durable signed transaction recovery, QR interoperability, custom network metadata polish. Production security audit, PCB/enclosure, EMC, battery, Bitcoin/Lightning and hardware PKE qualification are later work.

## Revised submission experience — owner direction, December 11
Prioritize a cohesive boot-to-demo experience over additional wallet infrastructure. This supersedes the earlier deferral of all contract interactions for the limited demonstration scope.

- Controlled contract playground: ERC-20 transfer, deceptive token identity, normal DEX swap, simulated compromised DEX, honeypot/sell restriction, blind versus clear signing. Use disposable accounts and local Anvil or isolated testnet fixtures; no real funds. Prefer OpenZeppelin and viem. Clearly distinguish host simulation from device-verified decoding; unknown calldata must not be presented as verified clear signing. No claim of universal scam detection.
- Connect haptic motor through validated driver circuitry and existing feedback hooks. Qualify PAM8302A analog-input amplifier with suitable audio source, supply and speaker; it is not an I2S decoder. Confirm pinout and power budget before soldering.
- Boot directly into branded BaoBAB welcome experience: cute animated baobab tree, playful welcome minigame, accelerometer pickup activation if hardware/driver is qualified, explicit button wake fallback, navigable app menu. Preserve wallet isolation and require explicit app entry and physical signing approval. Keep animation e-paper friendly and stop it during security prompts.
- Apply cohesive brand typography, icons, menu/footer conventions and audio/haptic feedback. Preserve known-good firmware and check RRAM after each integration. Prioritize boot/menu and demonstrable contract review; defer unsupported hardware features rather than jeopardize submission.
