#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_DIR="$ROOT/apps/welcome-device"
XOUS_CORE_DIR="${XOUS_CORE_DIR:-$ROOT/../xous-core-clean}"
EXPECTED_XOUS_REV="bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9"
TARGET="riscv32imac-unknown-xous-elf"
XOUS_RELEASE_DIR="$XOUS_CORE_DIR/target/$TARGET/release"
ELF="$APP_DIR/target/$TARGET/release/baobab-welcome-device"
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

echo "=== Build clean Dabao loader and Xous kernel ==="
if ! (cd "$XOUS_CORE_DIR" && cargo xtask dabao --no-timestamp); then
    # Pinned xtask expects SVD_PATH at build/SVD_PATH, while current Cargo
    # places build-script outputs under build/utralib/SVD_PATH.
    APP_SVD="$XOUS_RELEASE_DIR/build/SVD_PATH"
    GENERATED_SVD="$XOUS_RELEASE_DIR/build/utralib/SVD_PATH"
    if [[ ! -f "$APP_SVD" && -f "$GENERATED_SVD" ]]; then
        echo "Applying local SVD_PATH compatibility bridge for pinned xtask..."
        cp "$GENERATED_SVD" "$APP_SVD"
        (cd "$XOUS_CORE_DIR" && cargo xtask dabao --no-timestamp)
    else
        echo "Dabao image build failed for a reason other than the known SVD_PATH layout." >&2
        exit 1
    fi
fi

for image in loader.uf2 xous.uf2; do
    if [[ ! -f "$XOUS_RELEASE_DIR/$image" ]]; then
        echo "Missing clean Xous build artifact: $XOUS_RELEASE_DIR/$image" >&2
        exit 1
    fi
done

if ! command -v xous-app-uf2 >/dev/null 2>&1; then
    echo "Installing xous-tools (provides xous-app-uf2)..."
    cargo install xous-tools
fi

echo "=== Build standalone Welcome ELF ==="
(
    cd "$APP_DIR"
    cargo build --release --target "$TARGET" --features board-dabao --features bao1x --features utralib/bao1x
)

if [[ ! -f "$ELF" ]]; then
    echo "Expected Xous ELF was not produced: $ELF" >&2
    exit 1
fi

echo "=== Package standalone Welcome application image ==="
(
    cd "$APP_DIR"
    xous-app-uf2 --elf "$ELF"
)

if [[ ! -f "$APP_DIR/apps.uf2" ]]; then
    echo "xous-app-uf2 did not produce apps.uf2 in $APP_DIR" >&2
    exit 1
fi

mkdir -p "$CANDIDATE_DIR"
cp "$XOUS_RELEASE_DIR/loader.uf2" "$CANDIDATE_DIR/loader.uf2"
cp "$XOUS_RELEASE_DIR/xous.uf2" "$CANDIDATE_DIR/xous.uf2"
cp "$APP_DIR/apps.uf2" "$CANDIDATE_DIR/apps.uf2"

(
    cd "$APP_DIR"
    shasum -a 256 "$ELF" candidate/loader.uf2 candidate/xous.uf2 candidate/apps.uf2 > candidate-SHA256SUMS.txt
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

echo
echo "Clean candidate build complete:"
echo "  ELF:      $ELF"
echo "  loader:   $CANDIDATE_DIR/loader.uf2"
echo "  Xous:     $CANDIDATE_DIR/xous.uf2"
echo "  apps:     $CANDIDATE_DIR/apps.uf2"
echo "  hashes:   $APP_DIR/candidate-SHA256SUMS.txt"
echo
echo "No firmware was flashed."
