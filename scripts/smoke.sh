#!/usr/bin/env bash
# Baut den wasm-Compiler und prüft ihn an einer Smoke-Komponente.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

WASMER="${WASMER:-$HOME/.wasmer/bin/wasmer}"
if [ ! -x "$WASMER" ]; then
    WASMER="$(command -v wasmer || true)"
fi
if [ -z "$WASMER" ] || [ ! -x "$WASMER" ]; then
    echo "Fehler: wasmer nicht gefunden (erwartet unter ~/.wasmer/bin/wasmer)" >&2
    exit 1
fi

scripts/build-wasm.sh

mkdir -p testdata/smoke
cat > testdata/smoke/button.lite.tsx <<'EOF'
export default function Button(props: { label: string }) {
  return (
    <button onClick={() => console.log("clicked")}>
      {props.label}
    </button>
  );
}
EOF

ARTIFACT="target/wasm32-wasip1/release/mitosis-rs.wasm"
set +e
OUTPUT="$("$WASMER" run "$ARTIFACT" --volume .:/ -- testdata/smoke/button.lite.tsx 2>&1)"
STATUS=$?
set -e

if [ -n "$OUTPUT" ]; then
    printf '%s\n' "$OUTPUT"
fi

if [ "$STATUS" -ne 0 ]; then
    echo "Smoke-Test fehlgeschlagen: Exit-Code $STATUS" >&2
    exit 1
fi

if [ -z "${OUTPUT//[[:space:]]/}" ]; then
    echo "Smoke-Test fehlgeschlagen: leere Ausgabe" >&2
    exit 1
fi

echo "Smoke-Test OK"
