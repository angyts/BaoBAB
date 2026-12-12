#!/usr/bin/env bash
set -euo pipefail
# Historical entry point; all packaging and validation live in build.sh.
exec bash "$(dirname "${BASH_SOURCE[0]}")/build.sh" --clean "$@"
