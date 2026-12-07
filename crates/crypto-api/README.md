# BaoBaB crypto API

Hardware-independent protocol types shared by BaoBaB crypto clients and the future trusted Crypto Service.

This crate deliberately does not generate, store, import, export or sign with private keys. It is not a security boundary by itself. The trusted service must authenticate Xous IPC callers and enforce the device's global security policy.

Initial developer transaction networks are restricted to Bitcoin Testnet4 and Ethereum Sepolia. See [DEVICE_DEVELOPER_SIGNING.md](../../docs/design/DEVICE_DEVELOPER_SIGNING.md) for the architecture, storage gate and implementation stages.

Run tests with:

```sh
cargo test -p baobab-crypto-api
```
