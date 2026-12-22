#!/usr/bin/env bash
# Baut mitosis-rs für wasm32-wasip1 und prüft das Größenbudget.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip1"
ARTIFACT="target/${TARGET}/release/mitosis-rs.wasm"
SIZE_BUDGET_MB="${SIZE_BUDGET_MB:-3}"

if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
    rustup target add "$TARGET"
fi

cargo build --release --target "$TARGET"

if [ ! -f "$ARTIFACT" ]; then
    echo "Fehler: Artefakt nicht gefunden: $ARTIFACT" >&2
    exit 1
fi

BYTES="$(wc -c < "$ARTIFACT" | tr -d '[:space:]')"
SIZE_MB="$(awk -v b="$BYTES" 'BEGIN { printf "%.2f", b / 1024 / 1024 }')"

printf 'wasm: %s MB (%s Bytes)\n' "$SIZE_MB" "$BYTES"

if awk -v s="$SIZE_MB" -v b="$SIZE_BUDGET_MB" 'BEGIN { exit !(s > b) }'; then
    echo "Fehler: wasm-Größe ${SIZE_MB} MB überschreitet das Budget von ${SIZE_BUDGET_MB} MB" >&2
    exit 1
fi
