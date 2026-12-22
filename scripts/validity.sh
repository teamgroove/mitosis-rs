#!/usr/bin/env bash
# Gültigkeits-Gate: erzeugt Zielcode für alle Komponenten und alle Ziele und
# prüft, ob sich jede Ausgabe wieder einlesen lässt.
# Exit 0 nur, wenn alles parst (noch nicht implementierte Ziele werden als
# solche gemeldet und nicht mitgezählt).
set -uo pipefail
cd "$(dirname "$0")/.."

BIN="target/debug/mitosis-rs-validate"
if [ ! -x "$BIN" ]; then
  cargo build --quiet --bin mitosis-rs-validate || exit 2
fi

shopt -s nullglob
files=(testdata/challenges/*.lite.tsx testdata/components/*.lite.tsx)
if [ "${#files[@]}" -eq 0 ]; then
  echo "keine Komponenten gefunden" >&2
  exit 2
fi

"$BIN" "${files[@]}"
status=$?
exit "$status"
