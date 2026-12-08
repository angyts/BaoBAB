#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
APP_DIR="$ROOT/firmware/apps/welcome-device"
XOUS_CORE_DIR="${XOUS_CORE_DIR:-$ROOT/../xous-core-clean}"
EXPECTED_XOUS_REV="bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9"
TARGET="riscv32imac-unknown-xous-elf"
XOUS_RELEASE_DIR="$XOUS_CORE_DIR/target/$TARGET/release"
ELF="$APP_DIR/target/$TARGET/release/baobab-welcome-device"
SYSTEM_DIR="$ROOT/firmware/services/system-device"
SYSTEM_ELF="$SYSTEM_DIR/target/$TARGET/release/baobab-system"
CANDIDATE_DIR="$APP_DIR/candidate"
KNOWN_GOOD_BACKUP="${KNOWN_GOOD_BACKUP:-$HOME/Documents/Code/firmware-backups/xous-epaper-v5}"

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

# A failed build must never leave an older apps.uf2 looking like the current
# candidate. Preserve one timestamped copy outside candidate/, then invalidate
# all app-image outputs before starting compilation.
mkdir -p "$CANDIDATE_DIR" "$APP_DIR/candidate-archive"
if [[ -f "$CANDIDATE_DIR/apps.uf2" ]]; then
    ARCHIVE_STAMP="$(date +%Y%m%d-%H%M%S)"
    cp "$CANDIDATE_DIR/apps.uf2" "$APP_DIR/candidate-archive/apps-$ARCHIVE_STAMP.uf2"
    echo "Archived previous apps.uf2 as candidate-archive/apps-$ARCHIVE_STAMP.uf2"
fi
rm -f "$CANDIDATE_DIR/apps.uf2" \
    "$APP_DIR/candidate-SHA256SUMS.txt" \
    "$APP_DIR/candidate-BUILD-INFO.txt" \
    "$APP_DIR/candidate-process-inventory.txt" \
    "$XOUS_RELEASE_DIR/apps.uf2" \
    "$XOUS_RELEASE_DIR/apps.img" \
    "$XOUS_RELEASE_DIR/app-presign.img"
printf 'Build started for BaoBAB %s; no flashable apps.uf2 until successful completion.\\n' \
    "$(git -C "$ROOT" rev-parse HEAD)" > "$CANDIDATE_DIR/BUILD-INCOMPLETE.txt"

OVERLAY_SCRIPT="$ROOT/firmware/patches/xous-console-overlay/apply.py"
if [[ ! -f "$OVERLAY_SCRIPT" ]]; then
    echo "Missing source-controlled console overlay: $OVERLAY_SCRIPT" >&2
    exit 1
fi

if [[ -n "$(git -C "$XOUS_CORE_DIR" status --porcelain)" ]]; then
    # The only permitted Xous worktree modifications are the exact BaoBAB
    # console overlay. Its verifier rejects all unrelated dirty files.
    python3 "$OVERLAY_SCRIPT" "$XOUS_CORE_DIR"
else
    python3 "$OVERLAY_SCRIPT" "$XOUS_CORE_DIR"
fi

echo "=== Source revisions ==="
echo "BaoBAB: $(git -C "$ROOT" rev-parse HEAD)"
echo "Xous:   $ACTUAL_XOUS_REV"

echo "=== Run portable Welcome host tests ==="
(
    cd "$ROOT"
    cargo test -p baobab-welcome -p baobab-system-core -p baobab-system-api
)

echo "=== Install the pinned Xous compiler toolkit ==="
(
    cd "$XOUS_CORE_DIR"
    cargo xtask install-toolkit
)

echo "=== Build independent system discovery ELF ==="
(
    cd "$SYSTEM_DIR"
    cargo build --release --target "$TARGET"
)
test -f "$SYSTEM_ELF"

echo "=== Build Welcome ELF ==="
WELCOME_FEATURES=(--features board-dabao --features bao1x --features utralib/bao1x)
if [[ "${BAOBAB_DEBUG_BOOT:-1}" == "1" ]]; then
    WELCOME_FEATURES+=(--features debug-boot)
fi
if [[ "${BAOBAB_SOFTWARE_CRYPTO_DIAGNOSTICS:-0}" == "1" ]]; then
    WELCOME_FEATURES+=(--features software-crypto-diagnostics)
fi
(
    cd "$APP_DIR"
    cargo build --release --target "$TARGET" "${WELCOME_FEATURES[@]}"
)

if [[ ! -f "$ELF" ]]; then
    echo "Expected Xous ELF was not produced: $ELF" >&2
    exit 1
fi

echo "=== Build matching Dabao firmware and upstream console app ==="
build_dabao_image() {
    (
        cd "$XOUS_CORE_DIR"
        cargo xtask dabao dabao-console --no-timestamp
    )
}

if ! build_dabao_image; then
    # Pinned xtask expects SVD_PATH at build/SVD_PATH, while current Cargo
    # places build-script outputs under build/utralib/SVD_PATH.
    APP_SVD="$XOUS_RELEASE_DIR/build/SVD_PATH"
    GENERATED_SVD="$XOUS_RELEASE_DIR/build/utralib/SVD_PATH"
    if [[ ! -f "$APP_SVD" && -f "$GENERATED_SVD" ]]; then
        echo "Applying local SVD_PATH compatibility bridge for pinned xtask..."
        cp "$GENERATED_SVD" "$APP_SVD"
        build_dabao_image
    else
        echo "Dabao image build failed for a reason other than the known SVD_PATH layout." >&2
        exit 1
    fi
fi

for image in loader.uf2 xous.uf2; do
    if [[ ! -f "$XOUS_RELEASE_DIR/$image" ]]; then
        echo "Missing clean Dabao build artifact: $XOUS_RELEASE_DIR/$image" >&2
        exit 1
    fi
done

CONSOLE_ELF="$XOUS_RELEASE_DIR/dabao-console"
if [[ ! -f "$CONSOLE_ELF" ]]; then
    echo "Upstream dabao-console ELF was not built: $CONSOLE_ELF" >&2
    exit 1
fi

echo "=== Package console + Welcome using upstream Xous detached-app tools ==="
APP_PRESIGN="$XOUS_RELEASE_DIR/app-presign.img"
APP_SIGNED="$XOUS_RELEASE_DIR/apps.img"
PROCESS_INVENTORY="$APP_DIR/candidate-process-inventory.txt"

# This is the same xous-create-detached-app + xous-sign-image sequence used
# by xtask::Builder::create_detached_image(), with Welcome added as a second
# prebuilt ELF. In the pinned Xous revision:
# APP_RRAM_START - KERNEL_START = 0x260000.
(
    cd "$XOUS_CORE_DIR"
    cargo run --package xous-tools --bin xous-create-detached-app --features bao1x -- \
        "$APP_PRESIGN" \
        --inif "$CONSOLE_ELF" \
        --inif "$ELF" \
        --inif "$SYSTEM_ELF" \
        --detached-offset 0x260000 | tee "$PROCESS_INVENTORY"

    grep -F "PID 1: dabao-console" "$PROCESS_INVENTORY" >/dev/null
    grep -F "PID 2: baobab-welcome-device" "$PROCESS_INVENTORY" >/dev/null
    grep -F "PID 3: baobab-system" "$PROCESS_INVENTORY" >/dev/null

    cargo run --package xous-tools --bin xous-sign-image -- \
        --kernel-image "$APP_PRESIGN" \
        --kernel-key devkey/dev.key \
        --kernel-output "$APP_SIGNED" \
        --min-xous-ver v0.9.8-791 \
        --sig-length 768 \
        --with-jump \
        --bao1x \
        --function-code app
)

if [[ ! -f "$XOUS_RELEASE_DIR/apps.uf2" ]]; then
    echo "Combined detached apps.uf2 was not produced." >&2
    exit 1
fi

echo "=== Validate application RRAM boundary ==="
python3 - "$XOUS_RELEASE_DIR/apps.uf2" <<'PY'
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

mkdir -p "$CANDIDATE_DIR"
cp "$XOUS_RELEASE_DIR/loader.uf2" "$CANDIDATE_DIR/loader.uf2"
cp "$XOUS_RELEASE_DIR/xous.uf2" "$CANDIDATE_DIR/xous.uf2"
cp "$XOUS_RELEASE_DIR/apps.uf2" "$CANDIDATE_DIR/apps.uf2"

echo "=== Verify both detached applications are in apps.uf2 ==="
# Do not pipe strings directly into grep -q under set -o pipefail:
# grep may exit early after a match, causing strings to receive SIGPIPE and
# making a successful marker check look like a failure.
MARKER_FILE="$(mktemp)"
trap 'rm -f "$MARKER_FILE"' EXIT
strings "$CANDIDATE_DIR/apps.uf2" > "$MARKER_FILE"

if ! grep -F "dabao-console" "$MARKER_FILE" >/dev/null; then
    echo "ERROR: dabao-console marker missing from combined apps.uf2" >&2
    exit 1
fi
if ! grep -F "baobab-welcome-device" "$MARKER_FILE" >/dev/null; then
    echo "ERROR: baobab-welcome-device marker missing from combined apps.uf2" >&2
    exit 1
fi
if ! grep -F "[BAOBAB-SYSTEM]" "$MARKER_FILE" >/dev/null; then
    echo "ERROR: system service marker missing" >&2
    exit 1
fi
if ! grep -F "[WELCOME-INPUT]" "$MARKER_FILE" >/dev/null; then
    echo "ERROR: current Welcome input implementation marker missing from combined apps.uf2" >&2
    exit 1
fi
if ! grep -F "sleep display" "$MARKER_FILE" >/dev/null; then
    echo "ERROR: current console display-sleep command missing from combined apps.uf2" >&2
    exit 1
fi
grep -E "dabao-console|baobab-welcome-device" "$MARKER_FILE" | sort -u

(
    cd "$APP_DIR"
    shasum -a 256 "$ELF" "$SYSTEM_ELF" candidate/loader.uf2 candidate/xous.uf2 candidate/apps.uf2 > candidate-SHA256SUMS.txt
    shasum -a 256 -c candidate-SHA256SUMS.txt
)

if [[ -d "$KNOWN_GOOD_BACKUP" && -f "$KNOWN_GOOD_BACKUP/loader.uf2" ]]; then
    if cmp -s "$CANDIDATE_DIR/loader.uf2" "$KNOWN_GOOD_BACKUP/loader.uf2"; then
        echo "Known-good loader comparison: IDENTICAL (do not reflash loader)"
    else
        echo "WARNING: candidate loader differs from known-good backup."
        echo "Do not flash the loader without a separate review."
    fi
fi

{
    echo "BaoBAB commit: $(git -C "$ROOT" rev-parse HEAD)"
    echo "Xous commit: $ACTUAL_XOUS_REV"
    echo "Welcome debug boot: ${BAOBAB_DEBUG_BOOT:-1}"
    echo "Welcome software crypto diagnostics: ${BAOBAB_SOFTWARE_CRYPTO_DIAGNOSTICS:-0}"
    echo "Detached apps: dabao-console, baobab-welcome-device, baobab-system"
    echo "Packaging: xous-create-detached-app + xous-sign-image"
    echo "Console overlay: BaoBAB firmware/patches/xous-console-overlay/apply.py"
    echo "Console commands: app, epaper, buttons, haptic"
    echo "Console overlay source: $ROOT/firmware/patches/xous-console-overlay"
} > "$APP_DIR/candidate-BUILD-INFO.txt"

echo
echo "Clean combined Dabao candidate build complete:"
echo "  loader:   $CANDIDATE_DIR/loader.uf2"
echo "  Xous:     $CANDIDATE_DIR/xous.uf2"
echo "  apps:     $CANDIDATE_DIR/apps.uf2 (console + Welcome)"
echo "  hashes:   $APP_DIR/candidate-SHA256SUMS.txt"
echo "  build:    $APP_DIR/candidate-BUILD-INFO.txt"
echo "  process:  $PROCESS_INVENTORY"
echo
rm -f "$CANDIDATE_DIR/BUILD-INCOMPLETE.txt"
echo "No firmware was flashed."
