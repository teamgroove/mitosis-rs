#!/usr/bin/env bash
# Rust port: <component> <target> -> target code on stdout.
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: scripts/mine.sh <component> <target>" >&2
    exit 2
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KOMPONENTE="$1"
ZIEL="$2"

cd "$ROOT"
exec ./target/debug/mitosis-rs --compat -t "$ZIEL" "testdata/components/${KOMPONENTE}.lite.tsx"
