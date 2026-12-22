#!/usr/bin/env bash
# Baut mitosis-rs (cli) und mitosis-rs-build (build) für wasm32-wasip1
# und prüft das Größenbudget.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip1"
CLI_ARTIFACT="target/${TARGET}/release/mitosis-rs.wasm"
BUILD_ARTIFACT="target/${TARGET}/release/mitosis-rs-build.wasm"
SIZE_BUDGET_MB="${SIZE_BUDGET_MB:-3}"

if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
    rustup target add "$TARGET"
fi

cargo build --release --target "$TARGET" -p mitosis-rs-cli
cargo build --release --target "$TARGET" -p mitosis-rs-build

check_artifact() {
    local artifact="$1"
    local label="$2"
    if [ ! -f "$artifact" ]; then
        echo "Fehler: Artefakt nicht gefunden: $artifact" >&2
        exit 1
    fi

    local bytes size_mb
    bytes="$(wc -c < "$artifact" | tr -d '[:space:]')"
    size_mb="$(awk -v b="$bytes" 'BEGIN { printf "%.2f", b / 1024 / 1024 }')"

    printf 'wasm %s: %s MB (%s Bytes)
' "$label" "$size_mb" "$bytes"

    if awk -v s="$size_mb" -v b="$SIZE_BUDGET_MB" 'BEGIN { exit !(s > b) }'; then
        echo "Fehler: wasm-Größe ${size_mb} MB überschreitet das Budget von ${SIZE_BUDGET_MB} MB" >&2
        exit 1
    fi
}

check_artifact "$CLI_ARTIFACT" "mitosis-rs"
check_artifact "$BUILD_ARTIFACT" "mitosis-rs-build"
