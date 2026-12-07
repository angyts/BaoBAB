# BaoBaB system service

Migration stage: portable display orchestration, scheduling, pin lease model and input event logic are co-located here. They are still compiled through the Welcome core; this directory is not yet an executable or an enforced security boundary. Existing module names and behavior are preserved. Next extract a standalone crate and define IPC and ownership before launching a resident process. See [architecture](../../../docs/architecture/SYSTEM_SERVICES.md).
