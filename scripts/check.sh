#!/usr/bin/env bash
# A chain that must run before every merge — in this order.
#
# Reason: lanes that are green individually are not green together. On 2026-12-22,
# one lane merged 2879 lines of new code that the clippy lane had never seen —
# 13 new errors after the merge, with two previously green branches.
#
#   ./scripts/check.sh
#
set -uo pipefail
cd "$(dirname "$0")/.."

fail=0
step() {
  printf '\n=== %s ===\n' "$1"
}

step "0/3 build the binaries the tests invoke"
# crates/build/tests/build.rs startet target/debug/mitosis-rs. Ohne diesen Schritt
# fällt der Test in einem frischen Checkout durch, weil cargo test --workspace
# das CLI-Binary einer anderen Crate nicht baut.
if ! cargo build --workspace --locked --bins; then fail=1; fi

step "1/3 cargo test"
if ! cargo test --workspace --quiet 2>&1 | grep -E "^test result|^error"; then
  echo "cargo test failed"
  fail=1
fi
cargo test --workspace --quiet >/dev/null 2>&1 || fail=1

step "2/3 clippy -D warnings"
if ./scripts/clippy.sh; then :; else fail=1; fi

step "3/3 behavior against the goldens"
if python3 scripts/compare.py; then :; else fail=1; fi

if [ "$fail" -ne 0 ]; then
  printf '\nRED — do not merge.\n'
  exit 1
fi
printf '\nGREEN — mergeable.\n'
