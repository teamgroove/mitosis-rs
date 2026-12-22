#!/usr/bin/env bash
# Eine Kette, die vor jedem Merge laufen muss — in dieser Reihenfolge.
#
# Grund: einzeln grüne Lanes sind zusammen nicht grün. Am 22.12.2026 brachte
# eine Lane 2879 Zeilen neuen Code ein, den die clippy-Lane nie gesehen hatte —
# 13 neue Fehler nach dem Merge, bei zwei vorher grünen Branches.
#
#   ./scripts/check.sh
#
set -uo pipefail
cd "$(dirname "$0")/.."

fail=0
step() {
  printf '\n=== %s ===\n' "$1"
}

step "1/3 cargo test"
if ! cargo test --workspace --quiet 2>&1 | grep -E "^test result|^error"; then
  echo "cargo test fehlgeschlagen"
  fail=1
fi
cargo test --workspace --quiet >/dev/null 2>&1 || fail=1

step "2/3 clippy -D warnings"
if ./scripts/clippy.sh; then :; else fail=1; fi

step "3/3 Verhalten gegen die Goldens"
if python3 scripts/compare.py; then :; else fail=1; fi

if [ "$fail" -ne 0 ]; then
  printf '\nROT — nicht mergen.\n'
  exit 1
fi
printf '\nGRÜN — mergebar.\n'
