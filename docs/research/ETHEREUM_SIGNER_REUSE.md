# Ethereum signer reuse — research brief

9 December 2026. Internal submission deadline: night of December 12 Singapore time.

## Goal
Avoid reinventing cryptography, wallet lifecycle and platform security. Identify reusable, licensed, compatible code for BaoBAB's Sepolia-only defensive signer. Preserve the physically verified two-process console + Ethereum IPC baseline (eth ping -> pong), pinned Xous revision bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9, and canonical buttons/display drivers.

## Candidate leads (not yet audited)
- [RailBao](https://ethglobal.com/showcase/railbao-1gz22): reported Dabao/Xous Ethereum signer; investigate linked source, WebHID/CBOR, crypto and key lifecycle.
- [ethereum/ethereum-app](https://github.com/ethereum/ethereum-app): investigate reported dc34-app-eth-signer, QR transport, transaction parser and signing implementation. Verify upstream audit status.
- [BitBox02 firmware](https://github.com/BitBoxSwiss/bitbox02-firmware): reference for wallet lifecycle, physical confirmation and storage; hardware-specific mechanisms are not directly portable.
- [Xous core](https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9): authoritative pinned APIs for TRNG, keystore, IPC and boot/security integration.
- RustCrypto k256 and sha3: candidate secp256k1 and Keccak-256 libraries; verify versions, features, target compatibility and vectors.

## Research questions
For each candidate identify exact commit, licence, source paths and functions, dependencies, actual hardware/OS target, test evidence, known limitations and estimated integration effort. Trace entropy, mnemonic/BIP39, BIP32 derivation, key storage, signing, recovery parity, EIP-1559 parsing and physical authorization. Distinguish firmware signing keys from wallet keys. Inspect Xous keystore and manufacturer counter semantics; do not assume persistent storage is safe or that counters must be incremented. Determine which code can be reused unchanged, adapted, or only referenced. Check hackathon attribution/originality requirements.

## Constraints and deliverable
Read AGENTS.md, ROAD_TO_HACKATHON.md, HANDOFF.md, docs/SECURITY.md and engineering guidelines first. No real keys/funds, irreversible counters, fuses, bootloader changes, kernel upgrades, third process or replacement of working USB transport. No implementation or upstream imports during research. Prefer ephemeral device-generated key and native ETH Sepolia transaction with physical approval; mnemonic/persistence optional. Never trust host descriptions or permit arbitrary hash signing. Produce a concise evidence-backed reuse matrix, exact source links and smallest integration sequence, with blockers and explicit unknowns. Do not claim source has been audited or compiled unless verified. Record research findings in a separate docs/research file; avoid editing active implementation files.
