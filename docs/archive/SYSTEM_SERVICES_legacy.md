# BaoBaB system services architecture

Status: approved direction; not implemented or qualified.

Applications and console are peer IPC clients. A resident baobab-system executable owns display, input, haptic, audio and motion peripherals through canonical component drivers. A separate baobab-crypto process owns signing and keys. Xous must enforce access and isolation; application conventions alone are insufficient.

## Layout

- firmware/apps: application workflows and UI.
- firmware/services/system: resident peripheral owner and foreground arbitration.
- firmware/services/crypto: separate trusted signing boundary.
- firmware/api: versioned IPC definitions and client libraries.
- firmware/drivers: one canonical implementation per physical component, grouped by component.
- firmware/patches: upstream Xous integration overlays.

## Migration gates

1. Inventory dependencies and consolidate component modules without changing algorithms or pin assignments.
2. Extract display and input ownership into the resident system process; keep existing qualified GPIO default and explicit BIO lab mode.
3. Replace direct application driver imports with bounded IPC. Console is a diagnostic client, not a hardware owner.
4. Coordinate service readiness explicitly; verify process inventory, resource cleanup, memory budget and failure recovery.
5. Require host tests, pinned target build and physical UAT before claiming qualification.
6. Establish separate crypto authorization and transaction-bound physical approval before signing. No real funds or keys.

Do not introduce duplicate peripheral owners during migration. Preserve historical evidence and rollback.
