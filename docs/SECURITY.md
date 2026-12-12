# Security model — prototype

## 2026-12-10 SGT — physical crypto checkpoint and binding requirements
Supersedes earlier accelerator availability assessments, not wallet security gates. Evidence: [physical checkpoint](https://github.com/angyts/baobab-hardware-tests/blob/4a492dee4ec2b32b7a38c5c410a59f8173a7fde7/crypto/2026-12-09/PHYSICAL_CHECKPOINT.md), experimental build d9edecd, Xous ce9a96e16c18aaff69a3a17635c177c3e4026df6 with pre-#1021 USB rollback.
- Software RustCrypto remains default. CPU AES and SCE are explicit selectable backends for comparative testing; never silently substitute software when measuring hardware. CPU AES compiled in latest image, not timed in latest session.
- SCE Keccak public fixtures and eight sizes physically passed; median 0.138 ms for 3 bytes, 4.328 ms for 4096 bytes. Exact Ethereum Keccak padding, not SHA3 padding.
- Original CrossBar PKE C driver compiled, linked and executed cache workaround; preflight mode=0 clocks=0x1f busy=0 done=8 errors=0. Returned rc=-1 stage=1 status=0x8 before ECC initialization. No PKE arithmetic or ECDSA qualification. Preserve original manufacturer algorithms and audit platform adaptations against upstream Xous primordial/sce_rsa.rs. Do not enable for wallet secrets.
- One trusted HAL owner serializes shared SCE RAM and engines; kernel retains TRNG. No global reset, security downgrade, external DMA, boot/fuse/counter changes. Bounded waits, quarantine on failure, public fixtures only, no secret or keystroke logging. Mapping success is not proof of ownership.
- Require independent KATs, full-width ECC, field/order multiply and inverse, then ECDSA sign/verify/recover and negative cases, side-channel review, memory cleanup, authorization and entropy/storage gates before secret use. Record median/p95/max/raw samples, distinguish end-to-end from primitive latency. Add short/full modes and cancellation; disconnect is not cancellation.
- Next: decode FR 0x8, audit cache workaround/MIMMCR, register acknowledgements, RAM bounds and ownership; restore TRNG diagnostic (missing in latest console). Preserve verified USB rollback and matching loader. No more physical tests tonight. Restore known-good signer images before resuming signer UAT if experimental images remain installed.

---


**BaoBAB is NOT a production hardware wallet. Use only disposable testnet keys and testnet assets.**

## Trust boundaries

- **Untrusted host:** BaoBabConn, RPC responses, ENS names, transaction simulations, contract labels, AI (if added), and streamed speech.
- **Device responsibility:** Independently parse the exact unsigned transaction, validate the transaction chain ID and supported-operation allowlist, display verified fields, require physical approval, and sign only the approved payload.
- **Signing material:** Disposable testnet-only secret. Do not rely on undocumented or deprecated Baochip key slots. The official Baochip RRAM documentation describes a deprecated crypto key-slot region.
- **Boot / firmware:** Xous isolation, secure boot, signing services and physical resistance must be audited before any stronger claim.

## Required invariants

1. Multi-chain signing is intentional; Sepolia is the tested network. Use disposable testnet keys and assets only.
2. Never allow a host-provided explanation or audio clip to override device-derived facts.
3. Never sign an unknown or malformed payload by default.
4. Confirmation must be physically initiated after critical fields are shown.
5. A rejected or expired approval must not authorize signing. Disconnect is not a guaranteed cancellation of an already accepted device request; use physical cancellation and do not assume a signed transaction can be revoked.
6. The returned signature must correspond to the exact payload hash shown for approval.
7. No real wallet seed phrases, private keys or mainnet funds in development.

## Outstanding production requirements

Production keystore access control, authenticated firmware upgrades, secure boot, anti-rollback and production signing keys remain outstanding. AES-KWP wrapped storage is accepted for this experimental prototype only. CRC32 is accidental corruption detection, not authentication. The integrated launcher and signer share a process; this is not isolation of untrusted applications.

## Limits

Simulation uses a state snapshot and may not predict future contract behaviour, proxy upgrades, mempool ordering or off-chain consequences. ENS resolution on the host is a label, not independent identity proof. A correct MMU isolation test is not proof of production-grade key custody.

## Testing

Include positive and negative transaction fixtures, fuzzing of parsers where practical, chain-ID mismatch tests, misleading-description tests, and explicit hardware measurements. Do not test physical glitch attacks or irreversible boot/security counters on the only development board.

## Reporting

Please avoid publishing real secrets, private RPC URLs or identifying information in issues. Document suspected vulnerabilities privately with maintainers before disclosure.
