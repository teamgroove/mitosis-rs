#!/usr/bin/env bash
# Runs the adapter test matrix (docs/content/ADAPTER-TESTS.md) for every language integration.
#
# Builds the WebAssembly component and the C base (libmitosis.a/.so) once, transpiles the
# component with jco for Node, then runs each suite and checks that all nine case ids
# (t1..t9) appear in its source. Exit 0 only when every language is green and covered.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="wasm32-wasip2"
# A shared CARGO_TARGET_DIR (lane hygiene) moves the artifact out of ./target.
TDIR="${CARGO_TARGET_DIR:-$ROOT/target}"
COMPONENT="$TDIR/$TARGET/release/mitosis_rs_component.wasm"

CASES=(t1 t2 t3 t4 t5 t6 t7 t8 t9)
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

# php, ruby, lua and go consume adapters/c. Building it once keeps a missing .so from
# looking like four unrelated adapter failures.
build_c_base() {
    echo "== c base: adapters/c/build.sh"
    ( cd adapters/c && ./build.sh >/dev/null )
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

# how many case ids appear in a set of source files (`t1_…`, `"t1"`, `'t1 …'`, `t1 …`)
coverage() {
    local n=0 id
    for id in "${CASES[@]}"; do
        grep -qoE "${id}[_ \"']" "$@" 2>/dev/null && n=$((n + 1))
    done
    echo "$n"
}

record() {
    local lang="$1" covered="$2" rc="$3" state
    if   [ "$rc" -eq 127 ];   then state="missing toolchain"
    elif [ "$rc" -ne 0 ];     then state="RED (exit $rc)"
    elif [ "$covered" -ne 9 ]; then state="cases $covered/9"
    else                           state="ok"
    fi
    [ "$state" != "ok" ] && FAILED=1
    ROWS+=("$(printf '%-11s cases %s/9  exit %-3s %s' "$lang" "$covered" "$rc" "$state")")
}

# lang | dir | command | coverage glob | toolchain probe
SUITES=(
  "python|adapters/python|uv run --with wasmtime --with pytest --python 3.13 pytest -q tests|adapters/python/tests/*.py|uv"
  "javascript|adapters/js|node --test test/|adapters/js/test/*.mjs|node"
  "c|adapters/c|./build.sh >/dev/null && ./test|adapters/c/test.c|cc"
  "php|adapters/php|php -d ffi.enable=1 test/adapter_test.php|adapters/php/test/*.php|php"
  "ruby|adapters/ruby|ruby test/adapter_test.rb|adapters/ruby/test/*.rb|ruby"
  "lua|adapters/lua|make -s && lua5.4 test/adapter_test.lua|adapters/lua/test/*.lua|lua5.4"
  "go|adapters/go|go test ./...|adapters/go/*_test.go|go"
  "csharp|adapters/csharp|dotnet run --project MitosisRs.csproj|adapters/csharp/*.cs|dotnet"
  "java|adapters/java|./run.sh|adapters/java/src/*.java adapters/java/src/mitosisrs/*.java|javac"
)

build_component || true
build_c_base    || true

for suite in "${SUITES[@]}"; do
    IFS='|' read -r lang dir cmd glob probe <<<"$suite"
    echo
    echo "== $lang"
    if [ ! -d "$dir" ]; then
        echo "   $dir missing" >&2; record "$lang" 0 1; continue
    fi
    if ! command -v "$probe" >/dev/null 2>&1; then
        echo "   toolchain '$probe' is not installed" >&2
        record "$lang" "$(coverage $glob)" 127; continue
    fi
    if [ "$lang" = javascript ] && ! transpile_js; then
        echo "   transpile failed — suite not executed" >&2
        record "$lang" "$(coverage $glob)" 99; continue
    fi
    ( cd "$dir" && eval "$cmd" )
    record "$lang" "$(coverage $glob)" "$?"
done

echo
echo "== summary"
printf '%s\n' "${ROWS[@]}"
exit "$FAILED"
