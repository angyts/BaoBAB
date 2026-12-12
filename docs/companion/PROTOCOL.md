# BaoBabConn serial protocol

Normal firmware accepts only:

- `?`
- `version`
- `eth app status`
- `eth wallet status`
- `eth wallet address`
- `eth sign <hex>:<crc32>`

USB CDC uses 1,000,000 baud; commands terminate with carriage return. Signing uploads use eight-byte chunks separated by 40 ms in BaoBabConn. The console accepts 92, 128, 144 or 188 decoded bytes and an eight-digit hexadecimal CRC32. CRC32 detects accidental corruption, not authentication.

Application status responses are `BAOBAB/1 APP INACTIVE` and `BAOBAB/1 APP ETHEREUM`. Signing returns `BAOBAB/1 TX_OK` or `BAOBAB/1 TX_FAILED`; the signed transaction is delivered through the `BAOBAB/1 TX_SIGNED` log marker. The browser independently verifies the signed transaction before broadcast.

Wallet lifecycle operations are physical-only. The device independently reviews the actual signing payload. Browser data is untrusted. The obsolete birdsong protocol is retired.

Authoritative implementations: [normal console](../../firmware/apps/ethereum/console-normal.rs), [serial transport](../../companion/web/src/features/device/serial.js), [transaction implementation](../../firmware/apps/ethereum/src/transaction.rs).
