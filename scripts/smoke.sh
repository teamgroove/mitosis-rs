#!/usr/bin/env bash
# Builds the wasm compiler and checks it with a smoke component.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

WASMER="${WASMER:-$HOME/.wasmer/bin/wasmer}"
if [ ! -x "$WASMER" ]; then
    WASMER="$(command -v wasmer || true)"
fi
if [ -z "$WASMER" ] || [ ! -x "$WASMER" ]; then
    echo "error: wasmer not found (expected under ~/.wasmer/bin/wasmer)" >&2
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
    echo "smoke test failed: exit code $STATUS" >&2
    exit 1
fi

if [ -z "${OUTPUT//[[:space:]]/}" ]; then
    echo "smoke test failed: empty output" >&2
    exit 1
fi

echo "Smoke-Test OK"
