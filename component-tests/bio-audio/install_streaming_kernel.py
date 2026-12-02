#!/usr/bin/env python3
"""Install only the experimental streaming BIO I2S kernel into Xous.

The existing host-side i2s_audio.rs FIFO producer and module registry are left
untouched. A timestamped backup is made before the replacement. No build,
flash, commit, git reset, or other source modification is performed.
"""
from datetime import datetime
from pathlib import Path
import hashlib
import shutil
import sys

EXPECTED_SOURCE_SHA256 = None  # The Rust file contains macro source, not the raw 188-byte BIO payload.

if len(sys.argv) != 2:
    raise SystemExit("Usage: python3 install_streaming_kernel.py /path/to/xous-recovery")

repo = Path(__file__).resolve().parents[2]
source = repo / "component-tests/bio-audio/i2s_audio_kernel.rs"
root = Path(sys.argv[1]).expanduser().resolve()
target = root / "libs/bio-lib/src/i2s_audio_kernel.rs"
lib_rs = root / "libs/bio-lib/src/lib.rs"
producer = root / "libs/bio-lib/src/i2s_audio.rs"

for required in (source, target, lib_rs, producer):
    if not required.is_file():
        raise SystemExit(f"Missing required file: {required}. No files changed.")

lib_text = lib_rs.read_text()
if "pub mod i2s_audio_kernel;" not in lib_text:
    raise SystemExit("bio-lib/src/lib.rs does not register i2s_audio_kernel. No files changed.")

candidate = source.read_text()
required_tokens = (
    "bio_code!(i2s_audio_kernel",
    "BIO_AUDIO_BB5:",
    "BIO_AUDIO_BB7:",
    "MAX_FRAMES",
)
for token in required_tokens:
    if token not in candidate:
        raise SystemExit(f"Candidate source validation failed: missing {token!r}. No files changed.")

if source.resolve() == target.resolve():
    raise SystemExit("Source and destination unexpectedly resolve to the same path.")

backup = target.with_name(
    target.name + ".before-streaming-" + datetime.now().strftime("%Y%m%d-%H%M%S")
)
shutil.copy2(target, backup)
shutil.copy2(source, target)

source_hash = hashlib.sha256(source.read_bytes()).hexdigest()
target_hash = hashlib.sha256(target.read_bytes()).hexdigest()
if source_hash != target_hash:
    shutil.copy2(backup, target)
    raise SystemExit("Copy verification failed; original target restored from backup.")

print("Installed the experimental streaming BIO I2S kernel.")
print(f"Backup: {backup}")
print(f"Source SHA-256: {source_hash}")
print("The i2s_audio.rs FIFO producer and lib.rs module registry were not modified.")
print("No build, flash, or commit was performed.")
