# Board drivers

Canonical Xous hardware adapters, grouped by component. Still compiled into Welcome; not independent services yet.

- display/: GPIO and BIO SPI transports and transport selection.
- buttons/matrix.rs: nine-contact matrix.
- motion/mpu6050.rs: motion adapter.
- bio/diagnostics.rs: BIO diagnostics.

Portable controller/framebuffer and service logic remain in the Welcome core pending the next extraction. Haptic overlay remains unchanged. Do not instantiate competing owners. See [system services architecture](../../docs/architecture/SYSTEM_SERVICES.md).
