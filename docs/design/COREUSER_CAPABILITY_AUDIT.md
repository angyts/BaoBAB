# COREUSER and capability enforcement audit

Pinned Xous: bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. Source evidence only; no physical tests or security configuration changes.

## Findings

- libs/bao1x-hal/src/coreuser.rs defines Boot0, Boot1, Fw0, Fw1. TRUSTED_PID=3, intended for keystore; Fw0 is trusted and Fw1 is default. The kernel ASID 1 is explicitly Fw1. This is a hardware key/data-slot access classification, not an application capability manifest or general SCE access policy.
- Boot1 secboot.rs calls seal_boot1_keys after signature verification and developer erase policy, before jumping to the loader. Coreuser::protect seals the mapping and changes privilege interpretation. Do not invoke or modify it in diagnostics.
- The upstream comments explicitly state arbitrary privileged code execution can forge ASIDs. COREUSER does not defend against a compromised bootloader/kernel.
- xtask/src/main.rs Dabao service list places ticktimer then keystore; preserve process ordering and verify actual PID 3 at build/boot. Never allocate a new wallet or crypto service to PID 3.
- kernel/src/syscall.rs constructs IPC SenderID from actual sending PID; xous-rs/src/definitions/messages/sender.rs exposes sender.pid(). This authenticates the immediate sender under a trusted kernel, not publisher identity or process lifetime. Audit queued messages, PID reuse, detached image validation and loader identity before granting capabilities.
- services/keystore/src/main.rs registers the service without a connection limit and has a TODO about limiting connections. server.rs dispatches AES/KWP requests; store.rs derives keys using caller-provided domains. A domain string is not an ACL. Do not assume wrapping a wallet key with this API prevents another client from unwrapping it.
- libs/bao1x-api/src/offsets/dabao.rs explicitly sets SPI_FLASH_LEN, PDDB_LEN and SWAP_RAM_LEN to zero. APP_RRAM is an application image region, not a wallet database. No spare storage allocation has been established.
- Boot1 developer policy invokes secret erasure; persistence of a key wrapped under the existing keystore master key across developer boots is not established. Do not test with funded keys.

## Architecture decision

Keep existing keystore as sole Fw0 owner. Wallets and Welcome remain Fw1. Introduce a separately authorized Crypto Service in Fw1 initially, with kernel/loader-bound application identity, explicit operation grants and trusted physical review. Do not claim hardware key isolation for its RAM. Any future keystore extension must enforce caller authorization internally, including existing wrap/unwrap and AES oracle paths, before relying on it for wallet protection.

DEV policy must be authenticated boot/kernel policy, separate from irreversible silicon developer lifecycle. It permits only explicitly scoped additional capabilities; no bypass. Welcome diagnostics use public fixed vectors only and never gain transaction signing permission.

## Storage alternatives

1. Host-held authenticated encrypted blob, decrypted only on device: investigate existing keystore authorization and master-key persistence first. Host sees ciphertext only; rollback and recovery need design.
2. Dedicated external storage: requires verified board wiring and a supported owner/driver, authenticated encryption and power-loss recovery.
3. Explicit RAM-only disposable test mode: requires user agreement, qualified entropy and trusted review; never silently fallback or fund a key expected to survive reset.

No option is qualified yet. No private keys generated, no RRAM writes, no security locks/counters changed.

## Next gates

Audit loader verification and process identity registration, process termination/reuse, trusted input/display ownership, and key-wrap caller ACLs. Implement negative tests before enabling signing. Preserve existing console and Welcome display drivers. Verify exact source/build and physical evidence separately.

## Sources

All paths relative to https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9:
- libs/bao1x-hal/src/coreuser.rs
- bao1x-boot/boot1/src/secboot.rs
- libs/bao1x-api/src/offsets/dabao.rs
- kernel/src/syscall.rs
- xous-rs/src/definitions/messages/sender.rs
- services/keystore/src/main.rs
- services/keystore/src/platform/baosec/server.rs
- services/keystore/src/platform/baosec/store.rs
- xtask/src/main.rs
