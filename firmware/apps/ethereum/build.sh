#!/usr/bin/env bash
set -euo pipefail
APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$APP_DIR/../../.." && pwd)"
XOUS_CORE_DIR="${XOUS_CORE_DIR:-$ROOT/../xous-core-ce9a96e}"
TARGET=riscv32imac-unknown-xous-elf
EXPECTED=ce9a96e16c18aaff69a3a17635c177c3e4026df6
DEBUG_TOOLS="${BAOBAB_DEBUG_TOOLS:-0}"
MODE=--auto
while [[ $# -gt 0 ]]; do
    case "$1" in
        --debug) DEBUG_TOOLS=1 ;;
        --clean|--full|--console) MODE=--full ;;
        --auto) MODE=--auto ;;
        *) echo "Usage: build.sh [--clean] [--debug]" >&2; exit 1 ;;
    esac
    shift
done
case "$DEBUG_TOOLS" in
  1) FEATURES=(--features debug-tools); OUT="$APP_DIR/target/signer-candidate";;
  0) FEATURES=(--no-default-features); OUT="$APP_DIR/target/signer-release-candidate";;
  *) echo "BAOBAB_DEBUG_TOOLS must be 0 or 1" >&2; exit 1;;
esac
ELF="$APP_DIR/target/$TARGET/release/baobab-ethereum"
mkdir -p "$OUT"
rm -f "$OUT/apps.uf2" "$OUT/SHA256SUMS.txt" "$OUT/BUILD-INFO.txt"
test "$(git -C "$XOUS_CORE_DIR" rev-parse HEAD)" = "$EXPECTED"
USB_PATCH="$ROOT/firmware/patches/xous-usb-baseline/apply.py"

# Reject stale generated artwork before compiling the launcher.
python3 -m unittest discover -s "$ROOT/artwork" -v
(cd "$APP_DIR" && cargo build --locked --release --target "$TARGET" "${FEATURES[@]}")
test -f "$ELF"
# Build matching kernel/loader in the dedicated signer worktree.
RELEASE="$XOUS_CORE_DIR/target/$TARGET/release"

STAGE="$(mktemp -d "$OUT/.stage.XXXXXX")"
# Build stock console in a separate pinned checkout; preserve the diagnostic overlay.
STOCK_DIR="${BAOBAB_STOCK_XOUS_DIR:-$ROOT/../xous-core-signer-ce9a96e}"
if [[ ! -e "$STOCK_DIR" ]]; then
    git -C "$XOUS_CORE_DIR" worktree add --detach "$STOCK_DIR" "$EXPECTED"
fi
test "$(git -C "$STOCK_DIR" rev-parse HEAD)" = "$EXPECTED"
python3 "$USB_PATCH" "$STOCK_DIR"
# Apply only the exact, verified signer console change.
python3 "$APP_DIR/console-ping.py" "$STOCK_DIR" "$DEBUG_TOOLS"
trap 'rm -rf "$STAGE"' EXIT
CACHE="$OUT/.platform-cache"
mkdir -p "$CACHE"
# Conservative platform cache: invalidate on any relevant platform input change.
platform_key() {
    (
        cd "$STOCK_DIR"
        git rev-parse HEAD
        git diff --binary HEAD | shasum -a 256
        rustc -vV
        cargo -V
        rustup show active-toolchain
        shasum -a 256 "$USB_PATCH" "$APP_DIR/console-ping.py" "$APP_DIR/console-normal.rs" "$APP_DIR/console-debug.rs" "$APP_DIR/build.sh" Cargo.lock devkey/dev.key
        printf '%s\n' "$DEBUG_TOOLS" "${RUSTFLAGS:-}" "${CARGO_ENCODED_RUSTFLAGS:-}" "${CARGO_TARGET_RISCV32IMAC_UNKNOWN_XOUS_ELF_RUSTFLAGS:-}"
    ) | shasum -a 256 | awk '{print $1}'
}
KEY="$(platform_key)"
if [[ "$MODE" == --auto && -f "$CACHE/key" && "$(cat "$CACHE/key")" == "$KEY" ]] &&
    (cd "$CACHE" && shasum -a 256 -c SHA256SUMS.txt); then
    echo "Platform cache HIT: console, Xous and loader reused"
    PLATFORM="$CACHE"
else
    echo "Platform cache MISS: building matching console, Xous and loader"
(
    cd "$STOCK_DIR"
    LOCK_BEFORE="$(shasum -a 256 Cargo.lock)"
    cargo xtask install-toolkit
    if ! cargo xtask dabao dabao-console --no-timestamp; then
        APP_SVD="$STOCK_DIR/target/$TARGET/release/build/SVD_PATH"
        GENERATED_SVD="$STOCK_DIR/target/$TARGET/release/build/utralib/SVD_PATH"
        if [[ ! -f "$APP_SVD" && -f "$GENERATED_SVD" ]]; then
            cp "$GENERATED_SVD" "$APP_SVD"
            cargo xtask dabao dabao-console --no-timestamp
        else
            exit 1
        fi
    fi
    if [[ "$(shasum -a 256 Cargo.lock)" != "$LOCK_BEFORE" ]]; then
        echo "Upstream xtask changed Cargo.lock; refusing candidate" >&2
        exit 1
    fi
)
    RELEASE="$STOCK_DIR/target/$TARGET/release"
    rm -f "$CACHE/key"
    cp "$RELEASE/dabao-console" "$RELEASE/xous.uf2" "$RELEASE/loader.uf2" "$CACHE/"
    (cd "$CACHE" && shasum -a 256 dabao-console xous.uf2 loader.uf2 > SHA256SUMS.txt)
    platform_key > "$CACHE/key"
    PLATFORM="$CACHE"
fi
CONSOLE_ELF="$PLATFORM/dabao-console"
test -f "$CONSOLE_ELF"
if [[ "$DEBUG_TOOLS" == 1 ]]; then
    grep -F '"eth trng test"' "$STOCK_DIR/apps-dabao/dabao-console/src/cmds.rs"
    strings "$CONSOLE_ELF" > "$STAGE/console-strings.txt"
    grep -F "TRNG smoke test OK" "$STAGE/console-strings.txt"
    grep -F "Crypto self-test OK" "$STAGE/console-strings.txt"
    strings "$ELF" > "$STAGE/ethereum-strings.txt"
    grep -F "TRNG benchmark complete" "$STAGE/ethereum-strings.txt"
    grep -F "Crypto Keccak vector" "$STAGE/ethereum-strings.txt"
fi
python3 "$USB_PATCH" "$STOCK_DIR" --verify
# Use the verified matching cached platform bundle.
RELEASE="$PLATFORM"
test -f "$RELEASE/xous.uf2"
test -f "$RELEASE/loader.uf2"
validate_app_image() {
echo "=== Validate application RRAM boundary ==="
python3 - "$1" <<'PY'
import struct
import sys
from pathlib import Path

data = Path(sys.argv[1]).read_bytes()
start, limit = 0x602ffd00, 0x603da000
if not data or len(data) % 512:
    raise SystemExit("Invalid UF2 length")
end = start
for i in range(0, len(data), 512):
    magic0, magic1, flags, addr, size, num, total, family = struct.unpack_from("<8I", data, i)
    if (magic0, magic1) != (0x0a324655, 0x9e5d5157) or struct.unpack_from("<I", data, i+508)[0] != 0x0ab16f30:
        raise SystemExit("Invalid UF2 magic")
    if not 0 < size <= 476 or not start <= addr or addr + size > limit:
        raise SystemExit(f"Invalid application block {num}: {addr:#x}+{size}")
    end = max(end, addr + size)
print(f"RRAM boundary PASS: {len(data)//512} blocks, end={end:#x}, remaining={(limit-end)/1024:.2f} KiB")
PY
}

(
 cd "$STOCK_DIR"
 cargo run --locked --package xous-tools --bin xous-create-detached-app --features bao1x -- "$STAGE/app-presign.img" --inif "$CONSOLE_ELF" --inif "$ELF" --detached-offset 0x260000 | tee "$STAGE/inventory.txt"
 grep -F "PID 1: dabao-console" "$STAGE/inventory.txt"
 grep -F "PID 2: baobab-ethereum" "$STAGE/inventory.txt"
 test "$(grep -c 'PID [0-9]*:' "$STAGE/inventory.txt")" -eq 2
 cargo run --locked --package xous-tools --bin xous-sign-image -- --kernel-image "$STAGE/app-presign.img" --kernel-key devkey/dev.key --kernel-output "$STAGE/apps.img" --min-xous-ver v0.9.8-791 --sig-length 768 --with-jump --bao1x --function-code app
)
test -f "$STAGE/apps.uf2"
validate_app_image "$STAGE/apps.uf2"
strings "$STAGE/apps.uf2" > "$STAGE/markers.txt"
if [[ "$DEBUG_TOOLS" == 1 ]]; then
    grep -F '[BAOBAB-ETHEREUM]' "$STAGE/markers.txt"
else
    if grep -F '[BAOBAB-ETHEREUM]' "$STAGE/markers.txt"; then exit 1; fi
    strings "$CONSOLE_ELF" > "$STAGE/console-strings.txt"
    for forbidden in "eth ping" "eth wallet create" "eth wallet restore" "eth wallet reset" "eth trng test" "eth keyboard test" "eth storage test"; do
        if grep -F "$forbidden" "$STAGE/console-strings.txt"; then
            echo "Forbidden normal console command: $forbidden" >&2
            exit 1
        fi
    done
fi
grep -F 'dabao-console' "$STAGE/markers.txt" >/dev/null
cp "$RELEASE/xous.uf2" "$RELEASE/loader.uf2" "$STAGE/"
(cd "$STAGE" && shasum -a 256 apps.uf2 xous.uf2 loader.uf2 > SHA256SUMS.txt && shasum -a 256 -c SHA256SUMS.txt)
printf 'BaoBAB: %s\nXous: %s\nDetached apps: dabao-console, baobab-ethereum\nKernel/loader: verified platform cache with pinned pre-#1021 USB driver; verify hashes and installed compatibility before flash.\n' "$(git -C "$ROOT" rev-parse HEAD)" "$EXPECTED" > "$STAGE/BUILD-INFO.txt"
{
    echo "Welcome artwork source and generated sprite hashes:"
    shasum -a 256 "$ROOT/artwork/welcome-sprites.json" "$APP_DIR/src/sprites.rs"
    echo "Debug tools: $DEBUG_TOOLS"
    echo "Platform cache key: $KEY"
    echo "BaoBAB working tree status:"
    git -C "$ROOT" status --porcelain
    rustc -vV
    cargo -V
    rustup show active-toolchain
    shasum -a 256 "$APP_DIR/Cargo.lock" "$STOCK_DIR/Cargo.lock" "$APP_DIR/console-normal.rs" "$APP_DIR/console-debug.rs" "$APP_DIR/console-ping.py" "$USB_PATCH"
} >> "$STAGE/BUILD-INFO.txt"
for f in xous.uf2 loader.uf2 inventory.txt SHA256SUMS.txt BUILD-INFO.txt; do cp "$STAGE/$f" "$OUT/$f"; done
mv "$STAGE/apps.uf2" "$OUT/apps.uf2"
echo "Candidate: $OUT/apps.uf2"
echo "No firmware flashed. Verify installed kernel compatibility and rollback before apps-only flash."
