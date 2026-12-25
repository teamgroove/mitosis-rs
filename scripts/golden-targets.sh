#!/usr/bin/env bash
# Regenerate testdata/golden/targets/counter/<target>.txt: the CLI output for
# testdata/components/counter.lite.tsx in modern mode, one file per target.
#
# The goldens follow the CLI. A deliberate codegen change means regenerating
# them with this script; the adapter t9 tests compare adapter compile output
# against these files byte for byte. The byte comparison must not be
# normalised (no trimming, newline conversion, or reformatting).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

FIXTURE="testdata/components/counter.lite.tsx"
OUT="testdata/golden/targets/counter"

cargo build -q -p mitosis-rs-cli
BIN="${CARGO_TARGET_DIR:-$ROOT/target}/debug/mitosis-rs"
if [ ! -x "$BIN" ]; then
  echo "missing CLI binary: $BIN" >&2
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
NEXT="$TMP/counter"
mkdir -p "$NEXT"

count=0
while IFS= read -r target; do
  [ -n "$target" ] || continue
  "$BIN" -t "$target" "$FIXTURE" > "$NEXT/$target.txt"
  count=$((count + 1))
done < <("$BIN" --list)

rm -rf "$OUT"
mkdir -p "$OUT"
cp "$NEXT"/*.txt "$OUT"/
echo "generated $count target golden files in $OUT"
