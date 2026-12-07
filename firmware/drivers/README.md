# Board drivers

Canonical component implementations. Still compiled into Welcome or copied into the upstream diagnostic console; not independent services yet.

- display/: framebuffer, controller, portable SoftSPI, GPIO/BIO transports and selection.
- buttons/matrix.rs: nine-contact matrix.
- haptic/drv2605l.rs: shared DRV2605L transport and diagnostics; overlay copies this canonical file.
- motion/mpu6050.rs: motion adapter.
- bio/diagnostics.rs: BIO diagnostics.

Display scheduling, ownership and service orchestration remain in Welcome pending extraction. Do not instantiate competing owners. See [system services architecture](../../docs/architecture/SYSTEM_SERVICES.md).
