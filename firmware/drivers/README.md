# Shared board drivers

These modules are the canonical Xous hardware adapters for the current blue V1.5 BaoBAB assembly. Welcome imports them directly during the migration. They are not yet standalone services or a security boundary.

- `button_matrix.rs`: fixed nine-contact matrix, row settling, debounce and ambiguity detection.
- `gpio_spi.rs`: qualified GPIO display baseline.
- `bio_spi.rs`: opt-in experimental display transport.
- `display_io.rs`: transport selection.

Do not instantiate competing owners. Future applications must consume input events and display requests through trusted services, not import hardware adapters directly. HAL-enforced ownership, foreground authorization and crash recovery remain required before security applications use these services. Preserve the existing refresh policy and physical qualification evidence. See `docs/design/TRUSTED_DISPLAY_SERVICE_ARCHITECTURE.md` and `docs/design/HAL_DISPLAY_WORKER_IMPLEMENTATION.md`.
