#!/usr/bin/env bash
# Builds the WASIX app and deploys it to Wasmer Edge (api.mitosis.apps.aicore.run).
#
#   scripts/deploy-edge.sh              # version derived (see version_for_deploy)
#   scripts/deploy-edge.sh --dry-run    # build + inspect, deploy nothing
#   VERSION=0.0.7 scripts/deploy-edge.sh
#
# Exit codes: 0 deployed (or dry run ok), 2 nothing to deploy, 3 toolchain cannot build,
#             4 deploy failed, 5 deployed but /health does not report the expected version.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

WASMER="${WASMER:-$HOME/.wasmer/bin/wasmer}"
APP_DIR="deploy"
APP_MANIFEST="$APP_DIR/wasmer.toml"
EDGE_WASM="target/wasm32-wasmer-wasi/release/mitosis-edge.wasm"
HEALTH_URL="${HEALTH_URL:-https://api.mitosis.apps.aicore.run/health}"

DRY_RUN=0
[ "${1:-}" = "--dry-run" ] && DRY_RUN=1

say() { printf '%s\n' "$*"; }
fail() { local code="$1"; shift; printf 'error: %s\n' "$*" >&2; exit "$code"; }

# --- preconditions -------------------------------------------------------------------
[ -x "$WASMER" ] || command -v wasmer >/dev/null 2>&1 || \
    fail 3 "wasmer CLI not found (expected $WASMER or on PATH)"
"$WASMER" --version

command -v cargo-wasix >/dev/null 2>&1 || fail 3 "cargo-wasix is not installed"

# --- version: monotonic, and it follows the release tag once the tag overtakes the manifest --
manifest_version() {
    sed -n 's/^version = "\(.*\)"$/\1/p' "$APP_MANIFEST" | head -1
}

version_for_deploy() {
    local manifest="$1" tag="$2"
    python3 - "$manifest" "$tag" <<'PY'
import sys
manifest, tag = sys.argv[1], sys.argv[2].lstrip("v")
def parse(v):
    try: return tuple(int(x) for x in v.split("."))
    except ValueError: return (0, 0, 0)
m, t = parse(manifest), parse(tag)
if t > m: print(".".join(str(x) for x in t))
elif t == m: print(".".join(str(x) for x in (m[0], m[1], m[2] + 1)))
else: print(".".join(str(x) for x in (m[0], m[1], m[2] + 1)))
PY
}

MANIFEST_VERSION="$(manifest_version)"
[ -n "$MANIFEST_VERSION" ] || fail 3 "no version in $APP_MANIFEST"
TAG="$(git describe --tags --abbrev=0 2>/dev/null || echo v0.0.0)"
DEPLOY_VERSION="${VERSION:-$(version_for_deploy "$MANIFEST_VERSION" "$TAG")}"
say "app package version: $DEPLOY_VERSION (manifest $MANIFEST_VERSION, tag $TAG)"

# --- build ---------------------------------------------------------------------------
say "building $EDGE_WASM"
build_out="$(cargo wasix build --release -p mitosis-rs-edge 2>&1)"
build_status=$?
printf '%s\n' "$build_out" | tail -5

if [ "$build_status" -ne 0 ]; then
    if printf '%s' "$build_out" | grep -q "requires rustc"; then
        cat >&2 <<EOF
error: the WASIX toolchain cannot build this workspace.
  cargo-wasix bundles rustc $(rustup run wasix rustc --version 2>/dev/null | awk '{print $2}'),
  the oxc crates in Cargo.lock require a newer one (see the message above).
  Unblock options: a cargo-wasix release with rustc >= 1.98, or an older oxc pin.
  Nothing was deployed.
EOF
        exit 3
    fi
    fail 3 "cargo wasix build failed (exit $build_status)"
fi

[ -f "$EDGE_WASM" ] || fail 3 "build reported success but $EDGE_WASM is missing"
say "edge wasm: $(wc -c < "$EDGE_WASM") bytes"

if [ "$DRY_RUN" -eq 1 ]; then
    say "dry run: not deploying"
    exit 0
fi

# --- deploy --------------------------------------------------------------------------
# Authenticate via WASMER_TOKEN (CI) or the CLI's stored login (local). Checking
# `whoami` beats assuming: an unauthenticated deploy fails halfway with a registry error.
token_args=()
if [ -n "${WASMER_TOKEN:-}" ]; then
    token_args=(--token "$WASMER_TOKEN")
elif ! "$WASMER" whoami 2>/dev/null | grep -qi "logged into"; then
    fail 4 "not authenticated: set WASMER_TOKEN or run 'wasmer login'"
fi

cp "$APP_MANIFEST" "$APP_MANIFEST.bak"
trap 'mv -f "$APP_MANIFEST.bak" "$APP_MANIFEST"' EXIT
sed -i "s/^version = \".*\"$/version = \"$DEPLOY_VERSION\"/" "$APP_MANIFEST"

say "deploying $APP_DIR (app: mitosis-api, package version $DEPLOY_VERSION)"
# No --bump: the version above is derived, not left to the CLI.
if ! "$WASMER" deploy --dir "$APP_DIR" --non-interactive --publish-package \
        "${token_args[@]}"; then
    fail 4 "wasmer deploy failed"
fi

# --- verify: the running app must report the crate version it was built from ----------
expected="$(sed -n 's/^version = "\(.*\)"$/\1/p' crates/edge/Cargo.toml | head -1)"
say "checking $HEALTH_URL (expected version: $expected)"
for attempt in 1 2 3 4 5 6; do
    body="$(curl -fsS --max-time 10 "$HEALTH_URL" 2>/dev/null || true)"
    got="$(printf '%s' "$body" | python3 -c 'import sys,json;print(json.load(sys.stdin).get("version",""))' 2>/dev/null || true)"
    [ "$got" = "$expected" ] && { say "/health reports $got — deployed"; exit 0; }
    say "  attempt $attempt: /health version '$got'"
    sleep 10
done
fail 5 "deployed, but /health does not report $expected (got '$got')"
