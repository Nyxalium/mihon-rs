#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
EXE="$DIR/mihon-rs"
if [ "${1:-}" = "" ]; then
    exec "$EXE" "$DIR/library"
else
    exec "$EXE" "$1"
fi
