#!/usr/bin/env bash
# Validity gate: generates target code for all components and all targets and
# checks whether every output can be parsed again.
# Exit 0 only if everything parses (not-yet-implemented targets are reported
# as such and not counted).
set -uo pipefail
cd "$(dirname "$0")/.."

BIN="target/debug/mitosis-rs-validate"
if [ ! -x "$BIN" ]; then
  cargo build --quiet --bin mitosis-rs-validate || exit 2
fi

shopt -s nullglob
files=(testdata/challenges/*.lite.tsx testdata/components/*.lite.tsx)
if [ "${#files[@]}" -eq 0 ]; then
  echo "no components found" >&2
  exit 2
fi

"$BIN" "${files[@]}"
status=$?
exit "$status"
