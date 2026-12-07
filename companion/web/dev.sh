#!/usr/bin/env bash
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$HERE"

MIN_NODE_MAJOR=20
if ! command -v node >/dev/null 2>&1; then
  echo "Node.js ${MIN_NODE_MAJOR} or newer is required. Install it from https://nodejs.org/." >&2
  exit 1
fi
if ! command -v npm >/dev/null 2>&1; then
  echo "npm is required and normally ships with Node.js." >&2
  exit 1
fi

NODE_MAJOR="$(node -p 'Number(process.versions.node.split(".")[0])')"
if (( NODE_MAJOR < MIN_NODE_MAJOR )); then
  echo "Node.js ${MIN_NODE_MAJOR}+ is required; found $(node --version)." >&2
  exit 1
fi

ACTION="${1:-dev}"
if (( $# > 1 )); then
  echo "Usage: bash dev.sh [dev|install|test|build]" >&2
  exit 2
fi
case "$ACTION" in
  dev|install|test|build) ;;
  *)
    echo "Usage: bash dev.sh [dev|install|test|build]" >&2
    exit 2
    ;;
esac

echo "=== BaoBaB browser companion ==="
echo "Node: $(node --version)"
echo "npm:  $(npm --version)"
echo "Directory: $HERE"

# npm install installs/updates package.json dependencies and creates or refreshes
# package-lock.json. Commit the generated lockfile after reviewing it so future
# clean installs can use npm ci.
npm install --no-audit --no-fund

case "$ACTION" in
  install)
    echo "Dependencies installed. Start the app with: bash dev.sh"
    ;;
  test)
    npm test
    ;;
  build)
    npm test
    npm run build
    echo "Static site ready in: $HERE/dist"
    ;;
  dev)
    npm test
    echo "Starting Vite. Open the localhost URL printed below in Chrome or Edge."
    exec npm run dev
    ;;
esac
