#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_DIR="$ROOT/apps/welcome-device"
XOUS_CORE_DIR="${XOUS_CORE_DIR:-$ROOT/../xous-core-clean}"
EXPECTED_XOUS_REV="bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9"
TARGET="riscv32imac-unknown-xous-elf"
ELF="$APP_DIR/target/$TARGET/release/baobab-welcome-device"

if [[ ! -d "$XOUS_CORE_DIR/.git" ]]; then
    echo "Missing clean Xous checkout: $XOUS_CORE_DIR" >&2
    echo "Clone betrusted-io/xous-core beside BaoBAB and pin it to $EXPECTED_XOUS_REV." >&2
    exit 1
fi

ACTUAL_XOUS_REV="$(git -C "$XOUS_CORE_DIR" rev-parse HEAD)"
if [[ "$ACTUAL_XOUS_REV" != "$EXPECTED_XOUS_REV" ]]; then
    echo "Wrong Xous revision: $ACTUAL_XOUS_REV" >&2
    echo "Expected: $EXPECTED_XOUS_REV" >&2
    exit 1
fi

if [[ -n "$(git -C "$XOUS_CORE_DIR" status --porcelain)" ]]; then
    echo "Xous checkout is not clean; refusing a non-reproducible build." >&2
    git -C "$XOUS_CORE_DIR" status --short >&2
    exit 1
fi

echo "=== Install the pinned Xous compiler toolkit ==="
(
    cd "$XOUS_CORE_DIR"
    cargo xtask install-toolkit
)

if ! command -v xous-app-uf2 >/dev/null 2>&1; then
    echo "Installing xous-tools (provides xous-app-uf2)..."
    cargo install xous-tools
fi

echo "=== Build BaoBaB Welcome for Dabao ==="
(
    cd "$APP_DIR"
    cargo build --release --target "$TARGET"
)

if [[ ! -f "$ELF" ]]; then
    echo "Expected Xous ELF was not produced: $ELF" >&2
    exit 1
fi

echo "=== Package standalone app image ==="
(
    cd "$APP_DIR"
    xous-app-uf2 --elf "$ELF"
)

if [[ ! -f "$APP_DIR/apps.uf2" ]]; then
    echo "xous-app-uf2 did not produce apps.uf2 in $APP_DIR" >&2
    exit 1
fi

(
    cd "$APP_DIR"
    shasum -a 256 "$ELF" apps.uf2 > candidate-SHA256SUMS.txt
    shasum -a 256 -c candidate-SHA256SUMS.txt
)

echo
echo "Build complete. Candidate artifacts:"
echo "  ELF:     $ELF"
echo "  apps.uf2: $APP_DIR/apps.uf2"
echo "  hashes:   $APP_DIR/candidate-SHA256SUMS.txt"
echo
echo "This script does not flash the device."
