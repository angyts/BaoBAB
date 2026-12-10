# Roadmap — Baochip hackathon 2026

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
