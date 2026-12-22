#!/usr/bin/env bash
# Baut die WebAssembly-Component (WIT-Welt `compiler`), transpiliert sie mit
# jco für Node und vergleicht die Demo-Ausgabe byte-genau mit der WASI-CLI.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip2"
COMPONENT="target/${TARGET}/release/mitosis_rs_component.wasm"

if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
    rustup target add "$TARGET"
fi

cargo build --release --target "$TARGET" -p mitosis-rs-component
cargo build -p mitosis-rs-cli

magic="$(head -c 8 "$COMPONENT" | od -An -tx1 | tr -d ' \n')"
if [ "$magic" != "0061736d0d000100" ]; then
    # Rust liefert hier direkt eine Component; für ein Core-Modul wäre
    # `wasm-tools component new` der Fallback.
    if command -v wasm-tools >/dev/null 2>&1; then
        cp "$COMPONENT" "${COMPONENT%.wasm}.core.wasm"
        wasm-tools component new "${COMPONENT%.wasm}.core.wasm" -o "$COMPONENT"
    else
        echo "Fehler: $COMPONENT ist keine Component und wasm-tools fehlt" >&2
        exit 1
    fi
fi

if [ ! -d adapters/js/node_modules ]; then
    npm install --prefix adapters/js --no-audit --no-fund
fi

rm -rf adapters/js/out
npx --yes @bytecodealliance/jco transpile "$COMPONENT" -o adapters/js/out

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

node adapters/js/demo.mjs > "$TMP/demo.out"
./target/debug/mitosis-rs -t react testdata/components/counter.lite.tsx > "$TMP/cli.out"

if cmp -s "$TMP/demo.out" "$TMP/cli.out"; then
    printf 'component OK: %s (%s Bytes), Demo byte-gleich zur CLI (%s Bytes)\n' \
        "$COMPONENT" "$(wc -c < "$COMPONENT" | tr -d ' ')" "$(wc -c < "$TMP/demo.out" | tr -d ' ')"
    exit 0
fi
echo "component FEHLER: Demo-Ausgabe weicht von der CLI ab" >&2
cmp "$TMP/demo.out" "$TMP/cli.out" >&2 || true
exit 1
