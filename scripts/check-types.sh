#!/usr/bin/env bash
# The prop-type declarations must type-check.
#
# For every typed fixture under testdata/typed/ this script:
#   1. emits the React component and its `.d.ts` sidecar into a temp directory,
#   2. proves every prop the emitted component reads is declared in the sidecar,
#   3. type-checks a usage file against the declarations with
#      `tsc --noEmit --strict` — it must pass,
#   4. type-checks a wrong-usage file — it must fail, or the declarations would be
#      `any` in disguise.
# The untyped fixture must say `any` in its header instead of inventing a shape.
#
# Exit codes:
#   0  the declarations type-check
#   1  a declaration does not type-check (or a prop is missing from it)
#  77  BLOCKED: typescript could not be fetched, so the acceptance did not run.
#      Callers decide whether a blocked check is acceptable (release.yml warns);
#      the check itself is never silently skipped.
#
# `MITOSIS_TSC` overrides the compiler (e.g. a local node_modules/.bin/tsc); the
# default is the pinned `npx -y -p typescript@5 tsc`, so no lockfile is needed.
set -uo pipefail
cd "$(dirname "$0")/.."

fixtures=(testdata/typed/card.lite.tsx testdata/typed/toggle.lite.tsx testdata/typed/badge.lite.tsx testdata/typed/plain.lite.tsx)

bin=target/debug/mitosis-rs
if [ ! -x "$bin" ]; then
  echo "building $bin"
  cargo build --locked --bins -p mitosis-rs-cli >/dev/null || {
    echo "cannot build the CLI" >&2
    exit 1
  }
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/mitosis-rs-types-XXXXXX")
trap 'rm -rf "$work"' EXIT

if [ -n "${MITOSIS_TSC:-}" ]; then
  tsc() { "$MITOSIS_TSC" "$@"; }
else
  if ! command -v npx >/dev/null 2>&1; then
    echo "BLOCKED: npx is not available, so typescript@5 cannot be fetched" >&2
    exit 77
  fi
  # Exactly the command the spec names; npx caches outside the repo, so the
  # worktree stays clean and no lockfile is needed.
  tsc() { npx -y -p typescript@5 tsc "$@"; }
  if ! tsc --version >/dev/null 2>&1; then
    echo "BLOCKED: typescript@5 could not be fetched (no network?); the .d.ts acceptance did not run" >&2
    exit 77
  fi
fi

echo "typescript: $(tsc --version)"

if ! "$bin" -t react --emit-types --out-dir "$work" "${fixtures[@]}"; then
  echo "emitting the typed fixtures failed" >&2
  exit 1
fi

status=0

# 1. Every prop the emitted component reads must be declared in its sidecar. A
#    declaration that forgot a real prop is a wrong declaration, not a style issue.
for fixture in "${fixtures[@]}"; do
  stem=$(basename "$fixture" .lite.tsx)
  declaration="$work/$stem.d.ts"
  code="$work/$stem.jsx"
  [ -f "$declaration" ] || {
    echo "missing sidecar: $declaration" >&2
    status=1
    continue
  }
  while read -r prop; do
    [ -n "$prop" ] || continue
    # An untyped component declares `= any`, which accepts every prop; there is no
    # prop name to find and nothing is invented.
    if grep -qE "export type [A-Za-z_$][A-Za-z0-9_$]*Props = any;" "$declaration"; then
      break
    fi
    if ! grep -qE "(^|[^A-Za-z0-9_$])\"?${prop}\"?\??:" "$declaration"; then
      echo "$stem: emitted component reads props.$prop, but $stem.d.ts does not declare it" >&2
      status=1
    fi
  done < <(grep -oE 'props\.[A-Za-z_$][A-Za-z0-9_$]*' "$code" | sed 's/^props\.//' | sort -u)
done

# 2. The untyped fixture must be `any` and say so.
plain_header=$(sed -n '1,8p' "$work/plain.d.ts")
case "$plain_header" in
  *"no props type, so its props are typed as \`any\`"*) ;;
  *)
    echo "plain.d.ts header does not say its props are any:" >&2
    printf '%s\n' "$plain_header" >&2
    status=1
    ;;
esac
grep -q 'export type PlainProps = any;' "$work/plain.d.ts" || {
  echo "plain.d.ts must alias PlainProps to any" >&2
  status=1
}

cat >"$work/usage.tsx" <<'TS'
import Badge from "./badge";
import Card from "./card";
import Plain from "./plain";
import Toggle from "./toggle";

export const card = (
  <Card
    title="Card"
    count={2}
    tags={["a", "b"]}
    meta={{ a: 1, b: true }}
    status="on"
    onSelect={(id) => id.toUpperCase()}
  />
);
export const cardMinimal = (
  <Card title="Card" tags={[]} meta={{}} status="off" onSelect={() => {}} />
);
export const toggle = (
  <Toggle enabled variant="primary" items={[1, 2]} selected={undefined} />
);
export const toggleOptional = (
  <Toggle
    enabled={false}
    variant="secondary"
    items={[]}
    selected="x"
    label="L"
    onChange={(next) => !next}
  />
);
export const badge = <Badge label="new" count={1} tone={false} />;
export const plain = <Plain anything={42} />;
TS

cat >"$work/usage-bad.tsx" <<'TS'
import Card from "./card";
import Toggle from "./toggle";

export const badTitle = (
  <Card title={42} tags={[]} meta={{}} status="on" onSelect={() => {}} />
);
export const badStatus = (
  <Card title="x" tags={[]} meta={{}} status="maybe" onSelect={() => {}} />
);
export const badTags = (
  <Card title="x" tags={[1]} meta={{}} status="on" onSelect={() => {}} />
);
export const badVariant = (
  <Toggle enabled variant="tertiary" items={[]} selected="x" />
);
TS

cat >"$work/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "jsx": "preserve",
    "allowJs": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true,
    "types": []
  },
  "files": [
    "usage.tsx",
    "card.d.ts",
    "toggle.d.ts",
    "badge.d.ts",
    "plain.d.ts",
    "card.jsx",
    "toggle.jsx",
    "badge.jsx",
    "plain.jsx"
  ]
}
JSON
sed 's/"usage.tsx"/"usage-bad.tsx"/' "$work/tsconfig.json" >"$work/tsconfig-bad.json"

# 3. Valid usage must type-check. The emitted components are in the program too
#    (allowJs, not type-checked) so the declaration is read alongside its component.
if ! out=$(tsc --noEmit --strict -p "$work/tsconfig.json" 2>&1); then
  echo "a valid usage of the emitted components does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
fi

# 4. Wrong usage must fail — otherwise the declarations are `any` in disguise.
if tsc --noEmit --strict -p "$work/tsconfig-bad.json" >"$work/bad.log" 2>&1; then
  echo "wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  echo "wrong prop usage rejected: $(grep -c 'error TS' "$work/bad.log") type error(s)"
fi

if [ "$status" -ne 0 ]; then
  echo "type declarations are not valid" >&2
  exit 1
fi
echo "prop-type declarations type-check (tsc --noEmit --strict)"
