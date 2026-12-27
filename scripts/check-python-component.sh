#!/usr/bin/env bash
# Verifies that the Python adapter's bundled WebAssembly component matches a
# fresh build of the current core. With --refresh, replaces the bundled copy
# with that fresh build first.
#
# Requires the wasm32-wasip2 Rust target; no network access is attempted.
# The fresh build is deterministic for a given Rust toolchain, so refresh and
# check with the same toolchain (the release workflow uses its pinned job).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip2"
BUNDLED="adapters/python/mitosis_rs/mitosis_rs_component.wasm"
TDIR="${CARGO_TARGET_DIR:-$ROOT/target}"
FRESH="$TDIR/$TARGET/release/mitosis_rs_component.wasm"

usage() {
    cat <<'EOF'
Usage: scripts/check-python-component.sh [--refresh]

Builds mitosis-rs-component for wasm32-wasip2 from the current core and fails
if adapters/python/mitosis_rs/mitosis_rs_component.wasm differs byte for byte.

  --refresh   replace the bundled component with the fresh build
  -h, --help  show this help
EOF
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}

case "${1:-}" in
    "") ;;
    --refresh) ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
esac

if ! command -v rustup >/dev/null 2>&1 || \
   ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
    echo "error: Rust target $TARGET is not installed; cannot verify $BUNDLED" >&2
    echo "  install it (requires network): rustup target add $TARGET" >&2
    echo "  then run: scripts/check-python-component.sh --refresh" >&2
    echo "  hosts without the wasm toolchain must skip this check explicitly." >&2
    exit 2
fi

cargo build --release --locked --target "$TARGET" -p mitosis-rs-component

if [ ! -s "$FRESH" ]; then
    echo "error: fresh component not found: $FRESH" >&2
    exit 1
fi
magic="$(head -c 8 "$FRESH" | od -An -tx1 | tr -d ' \n')"
if [ "$magic" != "0061736d0d000100" ]; then
    echo "error: $FRESH is not a WebAssembly component (magic=$magic)" >&2
    exit 1
fi

if [ "${1:-}" = "--refresh" ]; then
    cp "$FRESH" "$BUNDLED"
    echo "refreshed $BUNDLED"
fi

if [ ! -s "$BUNDLED" ]; then
    echo "STALE: bundled component is missing or empty: $BUNDLED" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi

fresh_sha="$(sha256 "$FRESH")"
bundled_sha="$(sha256 "$BUNDLED")"
fresh_size="$(wc -c < "$FRESH" | tr -d '[:space:]')"
bundled_size="$(wc -c < "$BUNDLED" | tr -d '[:space:]')"

if [ "$fresh_sha" != "$bundled_sha" ]; then
    echo "STALE: bundled Python component does not match current core" >&2
    echo "  bundled:      $BUNDLED ($bundled_size bytes, sha256 $bundled_sha)" >&2
    echo "  fresh build:  $FRESH ($fresh_size bytes, sha256 $fresh_sha)" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi

echo "OK: $BUNDLED matches current core ($bundled_size bytes, sha256 $bundled_sha)"
