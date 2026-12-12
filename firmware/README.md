# BaoBAB firmware

The current product is the integrated Ethereum signer and elephant launcher in `apps/ethereum`. The normal image contains the restricted USB console and signer; engineering diagnostics require explicit opt-in.

From the repository root:

```sh
cargo test --locked --workspace
cargo test --locked --manifest-path firmware/apps/ethereum/Cargo.toml --no-default-features
bash firmware/apps/ethereum/build.sh
```

Use the pinned Xous checkout and toolchain described in [HANDOFF.md](../HANDOFF.md). The build script supports `--clean` and `--debug`. Normal artifacts are under `apps/ethereum/target/signer-release-candidate/`. Verify BUILD-INFO.txt, SHA256SUMS.txt and installed kernel/loader compatibility before flashing. Keep a known-good rollback bundle.

Wallet creation, restoration and deletion are physical-only. Native audio is not part of the product. Standalone hardware research belongs in [baobab-hardware-tests](https://github.com/angyts/baobab-hardware-tests).

Experimental prototype only; do not use real funds.
