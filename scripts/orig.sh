#!/usr/bin/env bash
# Verhält sich wie das originale Mitosis-CLI: <komponente> <ziel> -> Zielcode auf stdout.
set -euo pipefail

if [ "$#" -ne 2 ]; then
    echo "Aufruf: scripts/orig.sh <komponente> <ziel>" >&2
    exit 2
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KOMPONENTE="$1"
ZIEL="$2"

cd "$ROOT"
exec /home/agents/workspace/projects/mitosis-wasm/node_modules/.bin/mitosis compile -t "$ZIEL" "testdata/components/${KOMPONENTE}.lite.tsx"
