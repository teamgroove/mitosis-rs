#!/usr/bin/env bash
# C ABI acceptance: build the capi crate, compile crates/capi/tests/capi.c against
# it with the system cc, and run the harness.
#
# The harness compiles two fixtures (counter, button) to react/vue/svelte through
# mitosis_rs_compile_lite and compares the returned bytes with the CLI's stdout for
# the same invocation byte for byte. It does the same for one fixture compiled from
# IR JSON via mitosis_rs_compile_ir (IR emitted by `mitosis-rs --emit-ir`), and checks
# the error paths (bad target, bad IR, NULL input, panic) return NULL with a readable
# last_error while the process keeps running.
#
# Panic hook: the harness calls mitosis_rs_test_panic(), a test-only symbol compiled
# into the library by `--features test-hooks` (crates/capi/Cargo.toml). It is not in
# the public include/mitosis_rs.h header; it enters the same catch_unwind guard path
# as the public entry points and panics, proving a panic cannot abort the process.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

target_dir="${CARGO_TARGET_DIR:-$root/target}"
case "$target_dir" in
  /*) ;;
  *) target_dir="$root/$target_dir" ;;
esac

# Build the library with the test-only panic hook and the CLI whose stdout bytes the
# harness compares against. Cargo makes the no-op cases cheap.
cargo build --locked -p mitosis-rs-capi --features test-hooks >/dev/null
cargo build --locked -p mitosis-rs-cli --bin mitosis-rs >/dev/null

libdir="$target_dir/debug"
lib_so="$libdir/libmitosis_rs_capi.so"
lib_dylib="$libdir/libmitosis_rs_capi.dylib"
lib_a="$libdir/libmitosis_rs_capi.a"
if [ ! -f "$lib_so" ] && [ ! -f "$lib_dylib" ]; then
  echo "check-capi: missing libmitosis_rs_capi.so/.dylib under $libdir" >&2
  exit 1
fi
if [ ! -f "$lib_a" ]; then
  echo "check-capi: missing libmitosis_rs_capi.a under $libdir" >&2
  exit 1
fi
cli="$libdir/mitosis-rs"
[ -x "$cli" ] || {
  echo "check-capi: missing CLI binary at $cli" >&2
  exit 1
}

work=$(mktemp -d "${TMPDIR:-/tmp}/mitosis-rs-capi-XXXXXX")
trap 'rm -rf "$work"' EXIT
harness="$work/capi_harness"

cc -std=c11 -Wall -Wextra -Werror \
  -I "$root/crates/capi/include" \
  "$root/crates/capi/tests/capi.c" \
  -L "$libdir" -lmitosis_rs_capi -Wl,-rpath,"$libdir" \
  -o "$harness"

"$harness" "$root" "$cli"
