#!/usr/bin/env bash
# Checks all targets including tests with clippy and treats warnings as errors.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! cargo clippy --workspace --all-targets --all-features -- -D warnings; then
    echo "clippy failed: fix the warnings listed in our code (e.g. with 'cargo clippy --fix') and run again." >&2
    exit 1
fi

echo "clippy OK: 0 warnings with -D warnings."
