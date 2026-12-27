#!/usr/bin/env bash
# The prop-type declarations must type-check against the emitted components.
#
# Two layouts are produced by this compiler, and both are checked:
#
#   A. project build with `types: true` + `options.react.typescript: true`
#      emits `<stem>.tsx` next to `<stem>.d.ts`. TypeScript resolves `.tsx` before
#      `.d.ts`, so the component must carry its own props interface — the check
#      compiles the emitted `.tsx` itself and a consumer importing it.
#   B. `mitosis-rs --emit-types -t react --out-dir` emits `<stem>.jsx` next to
#      `<stem>.d.ts`; the declaration is the typed surface, and a `.tsx` consumer
#      importing `./card` must see the declared props.
#
# For both: valid usage must pass `tsc --noEmit --strict`, and wrong usage must fail
# with TS2322 (not just any TypeScript error — a failure for the wrong reason would
# prove nothing).
#
# Exit codes:
#   0  the declarations type-check
#   1  a declaration does not type-check (or a prop is missing from it)
#  77  BLOCKED: typescript or @types/react could not be fetched, so the acceptance
#      did not run. Callers decide whether a blocked check is acceptable
#      (release.yml warns); the check itself is never silently skipped.
#
# `MITOSIS_TSC` overrides the compiler (e.g. a local node_modules/.bin/tsc); the
# default is the pinned `npx -y -p typescript@5 tsc`, so no lockfile is needed.
set -uo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

fixtures=(testdata/typed/card.lite.tsx testdata/typed/toggle.lite.tsx testdata/typed/badge.lite.tsx testdata/typed/plain.lite.tsx)
project=testdata/project-types

bin="$root/target/debug/mitosis-rs"
build_bin="$root/target/debug/mitosis-rs-build"
# Always build: an existing binary is not a current binary. This check once reported a
# project build that emitted no .tsx at all, because target/debug/ still held the binary
# from before the type work. Cargo makes the no-op case cheap.
cargo build --locked --bins -p mitosis-rs-cli -p mitosis-rs-build >/dev/null || {
  echo "cannot build the binaries" >&2
  exit 1
}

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

# The emitted components import react; a consumer has @types/react. Install it into
# the throwaway directory so the repository stays untouched.
if ! npm install --prefix "$work" --no-save --no-audit --no-fund --silent "@types/react@18" >/dev/null 2>&1 \
  || [ ! -d "$work/node_modules/@types/react" ]; then
  echo "BLOCKED: @types/react could not be installed (no network?); the acceptance did not run" >&2
  exit 77
fi

status=0

# --- Layout A: project build, .tsx carries the declaration -----------------------
mkdir -p "$work/tsx"
# `--out-dir` keeps the repository clean: the build writes into the temp directory.
(cd "$project" && "$build_bin" --out-dir "$work/tsx-build") || {
  echo "project build failed" >&2
  exit 1
}
cp "$work"/tsx-build/react/src/*.tsx "$work"/tsx-build/react/src/*.d.ts "$work/tsx/" 2>/dev/null || {
  echo "project build did not emit the expected .tsx files" >&2
  exit 1
}

# The layout fix itself: the .tsx must declare its props, because it is what
# TypeScript resolves for `./panel` before the `.d.ts` next to it.
if ! grep -q 'interface PanelProps {' "$work/tsx/panel.tsx"; then
  echo "panel.tsx does not carry the props interface; the .d.ts would be shadowed" >&2
  status=1
fi
if ! grep -q 'function Panel(props: PanelProps)' "$work/tsx/panel.tsx"; then
  echo "panel.tsx props parameter is not typed" >&2
  status=1
fi
if ! grep -q 'function Note(props: any)' "$work/tsx/note.tsx"; then
  echo "untyped note.tsx must annotate props as any" >&2
  status=1
fi

cat >"$work/tsx/usage.tsx" <<'TS'
import Note from "./note";
import Panel from "./panel";

export const panel = (
  <Panel heading="Hi" collapsed rows={["a"]} align="start" onToggle={() => {}} />
);
export const note = <Note text="hi" />;
TS

cat >"$work/tsx/usage-bad.tsx" <<'TS'
import Panel from "./panel";

export const badHeading = (
  <Panel heading={42} rows={["a"]} align="start" onToggle={() => {}} />
);
export const badAlign = (
  <Panel heading="x" rows={["a"]} align="middle" onToggle={() => {}} />
);
export const badRows = (
  <Panel heading="x" rows={[1]} align="start" onToggle={() => {}} />
);
TS

cat >"$work/tsx/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "jsx": "react-jsx",
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "files": ["usage.tsx", "panel.tsx", "note.tsx"]
}
JSON
sed 's/"usage.tsx"/"usage-bad.tsx"/' "$work/tsx/tsconfig.json" >"$work/tsx/tsconfig-bad.json"

if ! out=$(tsc --noEmit --strict -p "$work/tsx/tsconfig.json" 2>&1); then
  echo "layout A: a valid usage of the emitted .tsx does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "layout A: emitted .tsx + valid usage accepted (exit 0)"
fi
if tsc --noEmit --strict -p "$work/tsx/tsconfig-bad.json" >"$work/tsx/bad.log" 2>&1; then
  echo "layout A: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/tsx/bad.log")
  echo "layout A: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "layout A: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/tsx/bad.log" >&2
    status=1
  fi
fi

# --- Layout B: CLI --emit-types, .jsx + .d.ts ------------------------------------
mkdir -p "$work/js"
if ! "$bin" -t react --emit-types --out-dir "$work/js" "${fixtures[@]}"; then
  echo "emitting the typed fixtures failed" >&2
  exit 1
fi

# Every prop the emitted component reads must be declared in its sidecar. A
# declaration that forgot a real prop is a wrong declaration, not a style issue.
for fixture in "${fixtures[@]}"; do
  stem=$(basename "$fixture" .lite.tsx)
  declaration="$work/js/$stem.d.ts"
  code="$work/js/$stem.jsx"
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

# The untyped fixture must be `any` and say so.
plain_header=$(sed -n '1,8p' "$work/js/plain.d.ts")
case "$plain_header" in
  *"no props type, so its props are typed as \`any\`"*) ;;
  *)
    echo "plain.d.ts header does not say its props are any:" >&2
    printf '%s\n' "$plain_header" >&2
    status=1
    ;;
esac
grep -q 'export type PlainProps = any;' "$work/js/plain.d.ts" || {
  echo "plain.d.ts must alias PlainProps to any" >&2
  status=1
}

cat >"$work/js/usage.tsx" <<'TS'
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
export const badge = <Badge label="new" count={1} tone={false} />;
export const plain = <Plain anything={42} />;
TS

cat >"$work/js/usage-bad.tsx" <<'TS'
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

cat >"$work/js/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "jsx": "react-jsx",
    "allowJs": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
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
sed 's/"usage.tsx"/"usage-bad.tsx"/' "$work/js/tsconfig.json" >"$work/js/tsconfig-bad.json"

if ! out=$(tsc --noEmit --strict -p "$work/js/tsconfig.json" 2>&1); then
  echo "layout B: a valid usage of the emitted .d.ts does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "layout B: .jsx + .d.ts + valid usage accepted (exit 0)"
fi
if tsc --noEmit --strict -p "$work/js/tsconfig-bad.json" >"$work/js/bad.log" 2>&1; then
  echo "layout B: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/js/bad.log")
  echo "layout B: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "layout B: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/js/bad.log" >&2
    status=1
  fi
fi

if [ "$status" -ne 0 ]; then
  echo "type declarations are not valid" >&2
  exit 1
fi
echo "prop-type declarations type-check: emitted .tsx and .jsx + .d.ts (tsc --noEmit --strict)"
