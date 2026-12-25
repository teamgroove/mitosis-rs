#!/usr/bin/env bash
# Baut libmitosis.a und test. Laedt bei Bedarf die Wasmtime-C-API herunter
# und baut die Component aus dem Workspace, falls ihre WASM noch fehlt.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$HERE"

WASMTIME_VERSION="${WASMTIME_VERSION:-52.0.1}"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64)  WT_TRIPLE="x86_64-linux" ;;
  aarch64|arm64) WT_TRIPLE="aarch64-linux" ;;
  *) echo "Nicht unterstuetzte Architektur: $ARCH" >&2; exit 1 ;;
esac

# 1) Component-WASM bauen, falls noetig.
WASM="${CARGO_TARGET_DIR:-$ROOT/target}/wasm32-wasip2/release/mitosis_rs_component.wasm"
if [ ! -f "$WASM" ]; then
  echo "[build] Baue Component (cargo build --release --target wasm32-wasip2 -p mitosis-rs-component)"
  (cd "$ROOT" && cargo build --release --target wasm32-wasip2 -p mitosis-rs-component)
fi
cp "$WASM" component.wasm

# 2) Wasmtime-C-API bereitstellen (Header + lib).
WT_DIR="${WASMTIME_DIR:-$HERE/vendor/wasmtime}"
if [ ! -f "$WT_DIR/include/wasmtime.h" ] || [ ! -f "$WT_DIR/lib/libwasmtime.so" ]; then
  echo "[build] Lade Wasmtime-C-API v$WASMTIME_VERSION ($WT_TRIPLE) ..."
  mkdir -p "$HERE/vendor"
  TARBALL="$HERE/vendor/wasmtime-v$WASMTIME_VERSION-$WT_TRIPLE-c-api.tar.xz"
  URL="https://github.com/bytecodealliance/wasmtime/releases/download/v$WASMTIME_VERSION/wasmtime-v$WASMTIME_VERSION-$WT_TRIPLE-c-api.tar.xz"
  if [ ! -f "$TARBALL" ]; then
    curl -fL --retry 3 -o "$TARBALL" "$URL"
  fi
  TMP="$HERE/vendor/.extract"
  rm -rf "$TMP" && mkdir -p "$TMP"
  tar -xJf "$TARBALL" -C "$TMP"
  SRC="$(find "$TMP" -maxdepth 1 -type d -name 'wasmtime-*' | head -n1)"
  rm -rf "$WT_DIR"
  mkdir -p "$WT_DIR"
  cp -a "$SRC/include" "$SRC/lib" "$WT_DIR/"
  rm -rf "$TMP"
fi

if [ "$WT_DIR" = "$HERE/vendor/wasmtime" ]; then
  make WASMTIME_DIR=vendor/wasmtime "$@"
else
  make WASMTIME_DIR="$WT_DIR" "$@"
fi
