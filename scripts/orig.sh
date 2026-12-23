#!/usr/bin/env bash
# Behaves like the original Mitosis CLI: <component> <target> -> target code on stdout.
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "usage: scripts/orig.sh <component> <target>" >&2
    exit 2
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KOMPONENTE="$1"
ZIEL="$2"

cd "$ROOT"
exec /home/agents/workspace/projects/mitosis-wasm/node_modules/.bin/mitosis compile -t "$ZIEL" "testdata/components/${KOMPONENTE}.lite.tsx"
