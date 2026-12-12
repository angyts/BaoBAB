# Current BaoBAB system architecture

The current product uses two application processes: restricted USB console and integrated Ethereum signer/launcher. The latter owns the physical input worker and display, with bounded haptic and motion operations. Shared system core is a library, not a resident service. Xous provides HAL, IPC, names, timing and logging.

The browser is untrusted. Wallet lifecycle and signing authorization are physical-only. Do not introduce competing hardware owners or allow motion to authorize signing.

The previous resident system-device and Welcome executables were retired. A separate trusted signing service and enforced peripheral access control remain future architecture work, not current security guarantees.

See [security model](../SECURITY.md), [firmware build](../../firmware/README.md) and [approved audit](../security/CODE_AUDIT_2026-12-12.md).
