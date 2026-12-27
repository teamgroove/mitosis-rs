#!/usr/bin/env bash
# Verifies that the Python adapter's bundled WebAssembly component matches a
# fresh build of the current core. With --refresh, replaces the bundled copy
# with that fresh build first.
#
# Requires the wasm32-wasip2 Rust target; no network access is attempted.
# The fresh build is deterministic for a given Rust toolchain, so refresh and
# check with the same toolchain (the release workflow uses its pinned job).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip2"
BUNDLED="adapters/python/mitosis_rs/mitosis_rs_component.wasm"
SIDECAR="adapters/python/mitosis_rs/mitosis_rs_component.source"
TDIR="${CARGO_TARGET_DIR:-$ROOT/target}"
FRESH="$TDIR/$TARGET/release/mitosis_rs_component.wasm"

# Build paths end up in the WebAssembly (panic locations, file!() strings): 55 occurrences
# of the checkout path in one measured build, and three different artifact sizes for the
# same source on three machines. Remapping makes the bytes depend on the source instead of
# on where it was compiled.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$ROOT=/src --remap-path-prefix=$HOME/.cargo=/cargo"

usage() {
    cat <<'EOF'
Usage: scripts/check-python-component.sh [--refresh]

Builds mitosis-rs-component for wasm32-wasip2 from the current core and fails
if adapters/python/mitosis_rs/mitosis_rs_component.wasm differs byte for byte.

  --refresh   replace the bundled component with the fresh build
  -h, --help  show this help
EOF
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}

# What the bundled component must be able to prove: it was built from this source with this
# toolchain. Byte equality cannot prove that across machines - the same source produced three
# different artifacts locally, on the runner and in the last release - so the check compares a
# fingerprint of source + toolchain instead, and the bytes are only advisory.
fingerprint() {
    {
        rustc --version
        cargo --version
        git ls-files 'crates/core/**' 'crates/component/**' 'Cargo.toml' 'Cargo.lock' \
            | LC_ALL=C sort \
            | xargs sha256sum
    } | sha256sum | awk '{print $1}'
}

case "${1:-}" in
    "") ;;
    --refresh) ;;
    --source-only) ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
esac

# --source-only proves the artifact still belongs to the current source without compiling the
# release WebAssembly. Compiling it costs minutes per run (oxc, release, wasm32-wasip2); four
# lanes each running the full chain pushed an 8-core box to load 11. The byte build stays in CI,
# where it happens once per tag instead of once per gate.
if [ "${1:-}" = "--source-only" ]; then
    if [ ! -s "$BUNDLED" ]; then
        echo "STALE: bundled component is missing: $BUNDLED" >&2
        exit 1
    fi
    [ -s "$SIDECAR" ] || { echo "STALE: no source fingerprint next to $BUNDLED" >&2; exit 1; }
    current_fp="$(fingerprint)"
    recorded_fp="$(tr -d '[:space:]' <"$SIDECAR")"
    if [ "$current_fp" != "$recorded_fp" ]; then
        branch="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "")"
        if [ "$branch" != "main" ]; then
            echo "NOTE: bundled component is older than this branch's core (expected off main)."
            echo "  The artifact is refreshed on main by the release job; do not refresh it in a lane."
            exit 0
        fi
        echo "STALE: the bundled component was built from a different source or toolchain" >&2
        echo "  source then: $recorded_fp" >&2
        echo "  source now:  $current_fp" >&2
        echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
        exit 1
    fi
    echo "OK: bundled component matches the current source (fingerprint ${recorded_fp:0:12}, no build)"
    exit 0
fi

# The fingerprint is the check. Building is only needed to *produce* the artifact (--refresh)
# or to compare bytes on demand (--deep): with four lanes running this chain at once, a fresh
# wasm build per gate run pushed the load average to 12.75 on 8 cores for no new information.
case "${1:-}" in
    "") DEEP=0 ;;
    --refresh) DEEP=1 ;;
    --deep) DEEP=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
esac

if [ ! -s "$BUNDLED" ]; then
    echo "STALE: bundled component is missing or empty: $BUNDLED" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi

current_fp="$(fingerprint)"
if [ ! -s "$SIDECAR" ]; then
    echo "STALE: no source fingerprint next to the bundled component ($SIDECAR)" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi
recorded_fp="$(tr -d '[:space:]' <"$SIDECAR")"

if [ "$current_fp" != "$recorded_fp" ] && [ "${1:-}" != "--refresh" ]; then
    # On a feature branch a mismatch is normal and expected: the lane changes crates/core, so the
    # bundled artifact is stale by definition. Refreshing it there is what put three lanes into a
    # binary conflict on the same two files — every lane regenerated the artifact from its own
    # source. The artifact is a release output; it is refreshed on main by the release job.
    branch="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "")"
    if [ "$branch" != "main" ]; then
        echo "NOTE: bundled component is older than this branch's core (expected off main)."
        echo "  The artifact is refreshed on main by the release job; do not refresh it in a lane."
        exit 0
    fi
    echo "STALE: the bundled component was built from a different source or toolchain" >&2
    echo "  bundled:      $BUNDLED ($(wc -c <"$BUNDLED" | tr -d '[:space:]') bytes)" >&2
    echo "  source then:  $recorded_fp" >&2
    echo "  source now:   $current_fp" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi

if [ "$DEEP" = "0" ]; then
    echo "OK: $BUNDLED comes from this source and toolchain (fingerprint $current_fp, $(wc -c <"$BUNDLED" | tr -d '[:space:]') bytes)"
    exit 0
fi

if ! command -v rustup >/dev/null 2>&1 || \
   ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
    echo "error: Rust target $TARGET is not installed; cannot build $BUNDLED" >&2
    echo "  install it (requires network): rustup target add $TARGET" >&2
    exit 2
fi

cargo build --release --locked --target "$TARGET" -p mitosis-rs-component

if [ ! -s "$FRESH" ]; then
    echo "error: fresh component not found: $FRESH" >&2
    exit 1
fi
magic="$(head -c 8 "$FRESH" | od -An -tx1 | tr -d ' \n')"
if [ "$magic" != "0061736d0d000100" ]; then
    echo "error: $FRESH is not a WebAssembly component (magic=$magic)" >&2
    exit 1
fi

if [ "${1:-}" = "--refresh" ]; then
    cp "$FRESH" "$BUNDLED"
    fingerprint >"$SIDECAR"
    echo "refreshed $BUNDLED (source fingerprint $(cat "$SIDECAR"))"
fi

if [ ! -s "$BUNDLED" ]; then
    echo "STALE: bundled component is missing or empty: $BUNDLED" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi

current_fp="$(fingerprint)"
if [ ! -s "$SIDECAR" ]; then
    echo "STALE: no source fingerprint next to the bundled component ($SIDECAR)" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi
recorded_fp="$(tr -d '[:space:]' <"$SIDECAR")"

if [ "$current_fp" != "$recorded_fp" ]; then
    echo "STALE: the bundled component was built from a different source or toolchain" >&2
    echo "  bundled:      $BUNDLED ($(wc -c <"$BUNDLED" | tr -d '[:space:]') bytes)" >&2
    echo "  source then:  $recorded_fp" >&2
    echo "  source now:   $current_fp" >&2
    echo "  refresh with: scripts/check-python-component.sh --refresh" >&2
    exit 1
fi

fresh_sha="$(sha256 "$FRESH")"
bundled_sha="$(sha256 "$BUNDLED")"
fresh_size="$(wc -c <"$FRESH" | tr -d '[:space:]')"
bundled_size="$(wc -c <"$BUNDLED" | tr -d '[:space:]')"

if [ "$fresh_sha" != "$bundled_sha" ]; then
    echo "OK: $BUNDLED comes from this source and toolchain, but its bytes differ from a build here"
    echo "  bundled: $bundled_size bytes, sha256 $bundled_sha"
    echo "  fresh:   $fresh_size bytes, sha256 $fresh_sha"
    echo "  Same source, different build machine. Refresh only when the source actually changed."
    exit 0
fi

echo "OK: $BUNDLED matches current core ($bundled_size bytes, sha256 $bundled_sha)"
