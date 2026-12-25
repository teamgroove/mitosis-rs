#!/usr/bin/env bash
# Runs the adapter test matrix (docs/ADAPTER-TESTS.md) for every language integration.
#
# Builds the WebAssembly component once, transpiles it with jco for Node, then runs
# each suite and checks that all eight case ids (t1..t8) appear in its source.
# Exit 0 only when every language is green and fully covered.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip2"
# A shared CARGO_TARGET_DIR (lane hygiene) moves the artifact out of ./target.
TDIR="${CARGO_TARGET_DIR:-$ROOT/target}"
COMPONENT="$TDIR/$TARGET/release/mitosis_rs_component.wasm"

CASES=(t1 t2 t3 t4 t5 t6 t7 t8)
FAILED=0
ROWS=()

build_component() {
    if [ ! -f "$COMPONENT" ]; then
        echo "== component: $COMPONENT missing, building"
        if ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
            rustup target add "$TARGET" >/dev/null 2>&1
        fi
        cargo build --release --target "$TARGET" -p mitosis-rs-component || return 1
    fi
    echo "== component: $COMPONENT"
}

transpile_js() {
    if [ ! -d adapters/js/node_modules ]; then
        npm install --prefix adapters/js --no-audit --no-fund >/dev/null 2>&1 || {
            echo "   npm install failed in adapters/js" >&2; return 1; }
    fi
    rm -rf adapters/js/out
    npx --yes @bytecodealliance/jco transpile "$COMPONENT" -o adapters/js/out >/dev/null 2>&1 || {
        echo "   jco transpile failed" >&2; return 1; }
}

# count how many case ids appear in a set of source files (`t1_…`, `"t1"`, `'t1 …'`)
coverage() {
    local files=("$@") n=0 id
    for id in "${CASES[@]}"; do
        grep -qoE "${id}[_ \"']" "${files[@]}" 2>/dev/null && n=$((n + 1))
    done
    echo "$n"
}

record() {
    local lang="$1" covered="$2" rc="$3"
    local state="ok"
    [ "$rc" -ne 0 ] && state="RED (exit $rc)"
    [ "$covered" -ne 8 ] && state="$state, cases $covered/8"
    [ "$state" != "ok" ] && FAILED=1
    ROWS+=("$(printf '%-11s cases %s/8  exit %-3s %s' "$lang" "$covered" "$rc" "$state")")
}

echo
echo "== python"
( cd adapters/python && uv run --with wasmtime --with pytest --python 3.13 pytest -q tests )
rc=$?
record python "$(coverage adapters/python/tests/*.py)" "$rc"

echo
echo "== javascript"
# A missing transpilate would turn into ERR_MODULE_NOT_FOUND and look like a test failure.
if transpile_js; then
    ( cd adapters/js && node --test test/ )
    rc=$?
else
    echo "   transpile failed — js suite not executed" >&2
    rc=99
fi
record javascript "$(coverage adapters/js/test/*.mjs)" "$rc"

echo
echo "== c"
( cd adapters/c && ./build.sh >/dev/null && ./test )
rc=$?
record c "$(coverage adapters/c/test.c)" "$rc"

echo
echo "== summary"
printf '%s\n' "${ROWS[@]}"
exit "$FAILED"
