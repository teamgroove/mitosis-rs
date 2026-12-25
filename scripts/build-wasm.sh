#!/usr/bin/env bash
# Builds mitosis-rs (cli) and mitosis-rs-build (build) for wasm32-wasip1
# and checks the size budget.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip1"
# Honor a shared CARGO_TARGET_DIR (lane hygiene); a hardcoded ./target reports "artifact
# not found" while cargo just built the file somewhere else.
TDIR="${CARGO_TARGET_DIR:-$ROOT/target}"
CLI_ARTIFACT="$TDIR/${TARGET}/release/mitosis-rs.wasm"
BUILD_ARTIFACT="$TDIR/${TARGET}/release/mitosis-rs-build.wasm"
# Getrennte Budgets: der Compiler soll klein bleiben, das Build-Binary traegt
# zusaetzlich den Transpiler (oxc) und ist deshalb deutlich groesser.
SIZE_BUDGET_MB="${SIZE_BUDGET_MB:-3}"
SIZE_BUDGET_MB_BUILD="${SIZE_BUDGET_MB_BUILD:-8}"

if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
    rustup target add "$TARGET"
fi

cargo build --release --target "$TARGET" -p mitosis-rs-cli
cargo build --release --target "$TARGET" -p mitosis-rs-build

check_artifact() {
    local artifact="$1"
    local label="$2"
    local budget="$3"
    if [ ! -f "$artifact" ]; then
        echo "error: artifact not found: $artifact" >&2
        exit 1
    fi

    local bytes size_mb
    bytes="$(wc -c < "$artifact" | tr -d '[:space:]')"
    size_mb="$(awk -v b="$bytes" 'BEGIN { printf "%.2f", b / 1024 / 1024 }')"

    printf 'wasm %s: %s MB (%s Bytes)
' "$label" "$size_mb" "$bytes"

    if awk -v s="$size_mb" -v b="$budget" 'BEGIN { exit !(s > b) }'; then
        echo "error: wasm size ${size_mb} MB exceeds the budget of ${budget} MB" >&2
        exit 1
    fi
}

check_artifact "$CLI_ARTIFACT" "mitosis-rs" "$SIZE_BUDGET_MB"
check_artifact "$BUILD_ARTIFACT" "mitosis-rs-build" "$SIZE_BUDGET_MB_BUILD"
