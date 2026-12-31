#!/usr/bin/env bash
# Build the C ABI library, copy its static archive beside the package, then run
# Blood check / lint / test from the package directory.
set -euo pipefail

PKG="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$PKG/../.." && pwd)"
BLOOD="${BLOOD:-$(command -v blood || true)}"
if [ -z "$BLOOD" ] && [ -x "$HOME/.local/bin/blood" ]; then
  BLOOD="$HOME/.local/bin/blood"
fi
if [ -z "$BLOOD" ]; then
  echo "blood not found on PATH or at ~/.local/bin/blood" >&2
  exit 2
fi

if [ -n "${CARGO_TARGET_DIR:-}" ]; then
  case "$CARGO_TARGET_DIR" in
    /*) TARGET_DIR="$CARGO_TARGET_DIR" ;;
    *) TARGET_DIR="$ROOT/$CARGO_TARGET_DIR" ;;
  esac
else
  TARGET_DIR="$ROOT/target"
fi

echo "Building mitosis-rs-capi and mitosis-rs-cli (target dir: $TARGET_DIR)"
(cd "$ROOT" && cargo build --locked -p mitosis-rs-capi -p mitosis-rs-cli)

mkdir -p "$PKG/vendor/lib"
# Prefer the static archive: linking it needs no LD_LIBRARY_PATH at runtime.
rm -f "$PKG/vendor/lib/libmitosis_rs_capi.so"
cp "$TARGET_DIR/debug/libmitosis_rs_capi.a" "$PKG/vendor/lib/libmitosis_rs_capi.a"

export MITOSIS_CLI="$TARGET_DIR/debug/mitosis-rs"
export MITOSIS_FIXTURE="$ROOT/testdata/typed/card.lite.tsx"

cd "$PKG"
echo "== blood check =="
"$BLOOD" check
echo "== blood lint =="
"$BLOOD" lint
echo "== blood test =="
"$BLOOD" test
