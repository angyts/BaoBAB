#!/bin/sh
set -eu
HERE="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
cd "$HERE"
PARTS="bundle-parts"
OUT="bio-i2s-simulator-source.tar.xz"
TMP="$OUT.tmp"
cat \
  "$PARTS/part-01.b64" \
  "$PARTS/part-02.b64" \
  "$PARTS/part-03.b64" \
  "$PARTS/part-04.b64" \
  "$PARTS/part-05.b64" \
  "$PARTS/part-06.b64" \
  "$PARTS/part-07.b64" \
  | base64 -D > "$TMP"
EXPECTED="31b26e7bacbb6451e40d2bc45a9a8f78b98c56cad1efd9d96aa03cd87a2892ed"
ACTUAL="$(shasum -a 256 "$TMP" | awk '{print $1}')"
if [ "$ACTUAL" != "$EXPECTED" ]; then
  echo "Archive checksum mismatch: $ACTUAL" >&2
  rm -f "$TMP"
  exit 1
fi
mv "$TMP" "$OUT"
echo "Reconstructed $OUT"
echo "SHA-256: $ACTUAL"
