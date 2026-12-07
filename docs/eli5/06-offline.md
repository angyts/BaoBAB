# Before boarding

On the Mac, in the repository, preserve local work and inspect git status. Pull only if appropriate for your branch.

```sh
git status
git pull --ff-only origin main
git rev-parse HEAD
git ls-files '*.rs'
rustup doc --book
rustup doc --std
```

If the docs are missing, while online run rustup component add rust-docs for your installed toolchain. Open the book and confirm it works offline. Install rust-analyzer and editor extensions now if desired; verify go-to-definition works. Cache dependencies for each manifest using cargo fetch --locked --manifest-path PATH (root Cargo.toml and the two device Cargo.toml files); this does not guarantee all custom build-script dependencies are cached. Preserve the pinned Xous checkout and related hardware research repository locally. Do not change toolchain pins just to make an offline test pass.

```sh
git grep -n 'unsafe' -- '*.rs'
git grep -n 'unwrap\|expect(' -- '*.rs'
git grep -n 'OP_INPUT_NEXT'
cargo test --offline --locked --workspace
```

The last command is a portable workspace test, not a device build. It may fail if dependencies or toolchain are not cached. Do not run flashing scripts. Read the target build script before executing it.

Suggested flight schedule: 30 min architecture and map; 60 min Rust Book ownership and enums; 60 min menu and queue; 60 min IPC; 60 min display and hardware; remaining time audit notes. Take breaks. No need to read every line in order.