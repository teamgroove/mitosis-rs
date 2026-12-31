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

step "0/8 build the binaries the tests invoke"
# crates/build/tests/build.rs runs target/debug/mitosis-rs. Without this step the test
# fails in a fresh checkout, because cargo test --workspace does not build the CLI
# binary of another crate.
if ! cargo build --workspace --locked --bins; then fail=1; fi

step "1/8 cargo test"
if ! cargo test --workspace --quiet 2>&1 | grep -E "^test result|^error"; then
  echo "cargo test failed"
  fail=1
fi
cargo test --workspace --quiet >/dev/null 2>&1 || fail=1

step "2/8 clippy -D warnings"
if ./scripts/clippy.sh; then :; else fail=1; fi

step "3/8 behavior against the goldens"
if python3 scripts/compare.py; then :; else fail=1; fi

# The bundled WebAssembly for the Python adapter is a shipped artifact. CI rejected a release
# because it was stale while this chain said green: the check lived only in the workflow. It
# belongs here, where every lane and every release runs it - but as a source-fingerprint check,
# not as a release build. Compiling that wasm costs minutes and four lanes pushed an 8-core box
# to load 11; the byte build stays in CI, once per tag.
step "4/8 the bundled Python component comes from this source"
if ./scripts/check-python-component.sh --source-only; then :; else fail=1; fi

# The prop-type sidecars are a shipped artifact claims are made about, and check-types.sh
# lived only in the workflow: a green local gate said nothing about it. It is a step here.
step "5/8 the emitted type declarations type-check"
if ./scripts/check-types.sh; then :; else fail=1; fi

# Published prose is read on machines that are not this one. A path like
# /home/<user>/... is wrong there, cannot be fixed by the reader and discloses the
# author's home directory, so it fails here instead of shipping.
step "6/8 no machine-local paths in published content"
if python3 scripts/check-no-local-paths.py; then :; else fail=1; fi

# The C ABI is a linkable product surface: a C consumer must get byte-identical
# output to the CLI, and errors/panics must cross the boundary as NULL + readable
# last_error without aborting. The script builds the crate, compiles tests/capi.c
# with the system cc and runs it.
step "7/8 C ABI harness matches CLI bytes and survives errors"
if ./scripts/check-capi.sh; then :; else fail=1; fi

if [ "$fail" -ne 0 ]; then
  printf '\nRED — do not merge.\n'
  exit 1
fi
printf '\nGREEN — mergeable.\n'
