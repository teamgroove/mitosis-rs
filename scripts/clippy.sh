#!/usr/bin/env bash
# Prüft alle Targets inklusive Tests mit clippy und behandelt Warnungen als Fehler.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! cargo clippy --workspace --all-targets --all-features -- -D warnings; then
    echo "clippy fehlgeschlagen: Bitte die genannten Warnungen im eigenen Code beheben (z. B. mit 'cargo clippy --fix') und erneut ausführen." >&2
    exit 1
fi

echo "clippy OK: 0 Warnungen mit -D warnings."
