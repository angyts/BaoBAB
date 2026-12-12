# Board drivers

Active Ethereum firmware uses BIO display SPI, BIO button matrix, DRV2605L and MPU6050. Shared system core retains framebuffer, controller, portable SoftSPI and tested policy modules. Preserve exclusive hardware ownership and secure display cleanup.

Standalone GPIO SPI and BIO diagnostics were archived in [baobab-hardware-tests](https://github.com/angyts/baobab-hardware-tests/tree/main/archive/baobab-legacy). Crypto vendor and SCE research sources remain preserved; production signing uses RustCrypto.
