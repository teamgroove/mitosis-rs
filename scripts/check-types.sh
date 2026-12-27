#!/usr/bin/env bash
# The prop-type declarations must type-check against the emitted components for all
# five typed targets: React, Solid, Vue, Svelte and Angular.
#
# Layouts checked:
#
#   A. project build with `types: true` + `options.react.typescript: true`
#      emits `<stem>.tsx` next to `<stem>.d.ts`. TypeScript resolves `.tsx` before
#      `.d.ts`, so the component must carry its own props interface — the check
#      compiles the emitted `.tsx` itself and a consumer importing it.
#   B. `mitosis-rs --emit-types -t react --out-dir` emits `<stem>.jsx` next to
#      `<stem>.d.ts`; the declaration is the typed surface, and a `.tsx` consumer
#      importing `./card` must see the declared props.
#   C. `mitosis-rs --emit-types` for Solid (`.jsx` + `.d.ts`), Vue
#      (`.vue` with defineProps/withDefaults + `.d.ts`), Svelte (`.svelte` with
#      `<script lang="ts">` annotations + `.d.ts`) and Angular (`.ts` class with
#      typed `@Input()` fields + `.d.ts`, whose sidecar exposes only those inputs),
#      each checked with the real toolchain: tsc for React/Solid/Angular, vue-tsc
#      for Vue, svelte-check for Svelte.
#   D. Solid project build with `types: true` + `options.solid.typescript: true`
#      emits `<stem>.tsx` next to `<stem>.d.ts`; the `.tsx` carries the props
#      interface and a consumer is compiled with tsc --noEmit --strict.
#
# For every target: valid usage must pass `--noEmit --strict` (or the target's
# checker), and wrong usage must fail with a type error (TS2322 for the tsc and
# vue-tsc consumers; svelte-check reports the same assignability errors and exits 1).
#
# Exit codes:
#   0  the declarations type-check for all five targets
#   1  a declaration does not type-check (or a prop is missing from it)
#  77  BLOCKED: typescript@5 or a target toolchain package could not be fetched, so
#      the acceptance did not run. Callers decide whether a blocked check is
#      acceptable (release.yml warns); the check itself is never silently skipped.
#
# `MITOSIS_TSC` overrides the compiler (e.g. a local node_modules/.bin/tsc); the
# default is the pinned `npx -y -p typescript@5 tsc`, so no lockfile is needed.
set -uo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

fixtures=(testdata/typed/card.lite.tsx testdata/typed/toggle.lite.tsx testdata/typed/badge.lite.tsx testdata/typed/plain.lite.tsx)
project=testdata/project-types
typed_target_fixture=testdata/typed-targets/profile.lite.tsx
vue_defaults_fixture=testdata/typed-targets/vue-defaults.lite.tsx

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
    echo "BLOCKED: typescript@5 could not be fetched (no network?); the type acceptance did not run" >&2
    exit 77
  fi
fi
echo "typescript: $(tsc --version)"

vue_tsc() { npx -y -p vue-tsc -p typescript@5 vue-tsc "$@"; }
if ! vue_tsc --version >/dev/null 2>&1; then
  echo "BLOCKED: vue-tsc could not be fetched (no network?); the Vue acceptance did not run" >&2
  exit 77
fi
echo "vue-tsc: $(vue_tsc --version 2>/dev/null | head -1)"

svelte_check() { npx -y -p svelte-check -p typescript@5 svelte-check "$@"; }
if ! svelte_check --version >/dev/null 2>&1; then
  echo "BLOCKED: svelte-check could not be fetched (no network?); the Svelte acceptance did not run" >&2
  exit 77
fi
echo "svelte-check: $(svelte_check --version 2>/dev/null | head -1)"

# The emitted components import their target runtime; consumers need its types.
# Install them into the throwaway directory so the repository stays untouched.
if ! npm install --prefix "$work" --no-save --no-audit --no-fund --silent \
    "@types/react@18" "solid-js@1" "vue@3" "svelte@4" "@angular/core@21" "@angular/common@21" >/dev/null 2>&1 \
  || [ ! -d "$work/node_modules/@types/react" ] \
  || [ ! -d "$work/node_modules/solid-js" ] \
  || [ ! -d "$work/node_modules/vue" ] \
  || [ ! -d "$work/node_modules/svelte" ] \
  || [ ! -d "$work/node_modules/@angular/core" ] \
  || [ ! -d "$work/node_modules/@angular/common" ]; then
  echo "BLOCKED: @types/react, solid-js, vue, svelte, @angular/core or @angular/common could not be installed (no network?); the acceptance did not run" >&2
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

# --- Layout B: CLI --emit-types, React .jsx + .d.ts ------------------------------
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

# --- Layout C: Solid .jsx + .d.ts (tsc) ------------------------------------------
mkdir -p "$work/solid"
if ! "$bin" -t solid --emit-types --out-dir "$work/solid" "$typed_target_fixture"; then
  echo "emitting the solid profile failed" >&2
  exit 1
fi
for f in profile.jsx profile.d.ts; do
  [ -f "$work/solid/$f" ] || { echo "solid: missing $f" >&2; status=1; }
done
cat >"$work/solid/usage.tsx" <<'TS'
import Profile from "./profile";

export const ok = (
  <Profile
    name="Ada"
    age={3}
    active={true}
    level="pro"
    tags={["a", "b"]}
    onSave={(value) => value.toUpperCase()}
  />
);
TS
cat >"$work/solid/usage-bad.tsx" <<'TS'
import Profile from "./profile";

export const bad = (
  <Profile name={42} age="old" active="yes" level="std" tags={[1]} onSave={() => {}} />
);
TS
cat >"$work/solid/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "jsx": "preserve",
    "jsxImportSource": "solid-js",
    "allowJs": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "files": ["usage.tsx", "profile.d.ts", "profile.jsx"]
}
JSON
sed 's/"usage.tsx"/"usage-bad.tsx"/' "$work/solid/tsconfig.json" >"$work/solid/tsconfig-bad.json"

if ! out=$(tsc --noEmit --strict -p "$work/solid/tsconfig.json" 2>&1); then
  echo "solid: a valid usage of the emitted .jsx + .d.ts does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "solid: .jsx + .d.ts + valid usage accepted (exit 0)"
fi
if tsc --noEmit --strict -p "$work/solid/tsconfig-bad.json" >"$work/solid/bad.log" 2>&1; then
  echo "solid: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/solid/bad.log")
  echo "solid: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "solid: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/solid/bad.log" >&2
    status=1
  fi
fi

# --- Layout D: Solid project build, .tsx carries the declaration (tsc) -----------
mkdir -p "$work/solid-project/src" "$work/solid-project-out" "$work/solid-tsx"
cp "$typed_target_fixture" "$work/solid-project/src/profile.lite.tsx"
cat >"$work/solid-project/mitosis.config.json" <<'JSON'
{
  "files": "src/**/*.lite.tsx",
  "targets": ["solid"],
  "dest": "dist",
  "types": true,
  "options": {
    "solid": { "typescript": true }
  }
}
JSON
if ! (cd "$work/solid-project" && "$build_bin" --out-dir "$work/solid-project-out") >"$work/solid-project/build.log" 2>&1; then
  echo "solid project build failed:" >&2
  cat "$work/solid-project/build.log" >&2
  status=1
else
  for f in profile.tsx profile.d.ts; do
    [ -f "$work/solid-project-out/solid/src/$f" ] || {
      echo "solid project build: missing $f" >&2
      status=1
    }
  done
  if [ -f "$work/solid-project-out/solid/src/profile.tsx" ]; then
    grep -q 'interface ProfileProps {' "$work/solid-project-out/solid/src/profile.tsx" || {
      echo "solid project build: profile.tsx does not carry the props interface" >&2
      status=1
    }
    grep -q 'function Profile(props: ProfileProps) {' "$work/solid-project-out/solid/src/profile.tsx" || {
      echo "solid project build: profile.tsx props parameter is not typed" >&2
      status=1
    }
    cp "$work/solid-project-out/solid/src/profile.tsx" "$work/solid-tsx/profile.tsx"
  fi
  if [ -f "$work/solid-project-out/solid/src/profile.d.ts" ]; then
    cp "$work/solid-project-out/solid/src/profile.d.ts" "$work/solid-tsx/profile.d.ts"
  fi
fi
cat >"$work/solid-tsx/usage.tsx" <<'TS'
import Profile from "./profile";

export const ok = (
  <Profile
    name="Ada"
    age={3}
    active={true}
    level="pro"
    tags={["a", "b"]}
    onSave={(value) => value.toUpperCase()}
  />
);
TS
cat >"$work/solid-tsx/usage-bad.tsx" <<'TS'
import Profile from "./profile";

export const bad = (
  <Profile name={42} age="old" active="yes" level="std" tags={[1]} onSave={() => {}} />
);
TS
cat >"$work/solid-tsx/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "jsx": "preserve",
    "jsxImportSource": "solid-js",
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "files": ["usage.tsx", "profile.tsx"]
}
JSON
sed 's/"usage.tsx"/"usage-bad.tsx"/' "$work/solid-tsx/tsconfig.json" >"$work/solid-tsx/tsconfig-bad.json"
if ! out=$(tsc --noEmit --strict -p "$work/solid-tsx/tsconfig.json" 2>&1); then
  echo "solid project build: a valid usage of the emitted .tsx does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "solid project build: emitted .tsx + valid usage accepted (exit 0)"
fi
if tsc --noEmit --strict -p "$work/solid-tsx/tsconfig-bad.json" >"$work/solid-tsx/bad.log" 2>&1; then
  echo "solid project build: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/solid-tsx/bad.log")
  echo "solid project build: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "solid project build: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/solid-tsx/bad.log" >&2
    status=1
  fi
fi

# --- Layout C: Vue .vue with defineProps + .d.ts (vue-tsc) -----------------------
mkdir -p "$work/vue"
if ! "$bin" -t vue --emit-types --out-dir "$work/vue" "$typed_target_fixture"; then
  echo "emitting the vue profile failed" >&2
  exit 1
fi
for f in profile.vue profile.d.ts; do
  [ -f "$work/vue/$f" ] || { echo "vue: missing $f" >&2; status=1; }
done
cat >"$work/vue/usage.vue" <<'VUE'
<script setup lang="ts">
import Profile from "./profile.vue";
</script>
<template>
  <Profile
    name="Ada"
    :age="3"
    :active="true"
    level="pro"
    :tags="['a', 'b']"
    :onSave="(value: string) => value.toUpperCase()"
  />
</template>
VUE
cat >"$work/vue/usage-bad.vue" <<'VUE'
<script setup lang="ts">
import Profile from "./profile.vue";
</script>
<template>
  <Profile
    :name="42"
    :age="3"
    :active="true"
    level="std"
    :tags="[1]"
    :onSave="() => {}"
  />
</template>
VUE
cat >"$work/vue/sidecar-usage.ts" <<'TS'
import { h } from "vue";
import Profile from "./profile";

export const ok = h(Profile, {
  name: "Ada",
  age: 3,
  active: true,
  level: "pro",
  tags: ["a"],
  onSave: (value: string) => value.toUpperCase(),
});
TS
cat >"$work/vue/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "include": ["profile.vue", "profile.d.ts", "usage.vue", "sidecar-usage.ts"]
}
JSON
cat >"$work/vue/tsconfig-bad.json" <<'JSON'
{
  "extends": "./tsconfig.json",
  "include": ["profile.vue", "usage-bad.vue"]
}
JSON

if ! out=$(cd "$work/vue" && vue_tsc --noEmit -p tsconfig.json 2>&1); then
  echo "vue: a valid usage of the emitted .vue + .d.ts does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "vue: .vue defineProps + .d.ts + valid usage accepted (exit 0)"
fi
if (cd "$work/vue" && vue_tsc --noEmit -p tsconfig-bad.json) >"$work/vue/bad.log" 2>&1; then
  echo "vue: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/vue/bad.log")
  echo "vue: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "vue: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/vue/bad.log" >&2
    status=1
  fi
fi

# --- Layout C: Vue withDefaults branch ------------------------------------------
mkdir -p "$work/vue-defaults"
if ! "$bin" -t vue --emit-types --out-dir "$work/vue-defaults" "$vue_defaults_fixture"; then
  echo "emitting the vue default-props fixture failed" >&2
  exit 1
fi
for f in vue-defaults.vue vue-defaults.d.ts; do
  [ -f "$work/vue-defaults/$f" ] || { echo "vue defaults: missing $f" >&2; status=1; }
done
if [ -f "$work/vue-defaults/vue-defaults.vue" ]; then
  grep -q 'withDefaults(defineProps<DefaultsProps>(), {' "$work/vue-defaults/vue-defaults.vue" || {
    echo "vue defaults: component does not use withDefaults for its default props" >&2
    status=1
  }
  grep -q '  count: 2,' "$work/vue-defaults/vue-defaults.vue" || {
    echo "vue defaults: default for count is missing" >&2
    status=1
  }
  grep -q '  active: true,' "$work/vue-defaults/vue-defaults.vue" || {
    echo "vue defaults: default for active is missing" >&2
    status=1
  }
fi
cat >"$work/vue-defaults/usage.vue" <<'VUE'
<script setup lang="ts">
import Defaults from "./vue-defaults.vue";
</script>
<template>
  <Defaults title="Hello" />
  <Defaults title="World" :count="5" :active="false" />
</template>
VUE
cat >"$work/vue-defaults/usage-bad.vue" <<'VUE'
<script setup lang="ts">
import Defaults from "./vue-defaults.vue";
</script>
<template>
  <Defaults :title="42" :count="'many'" :active="'yes'" />
</template>
VUE
cat >"$work/vue-defaults/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "include": ["vue-defaults.vue", "vue-defaults.d.ts", "usage.vue"]
}
JSON
cat >"$work/vue-defaults/tsconfig-bad.json" <<'JSON'
{
  "extends": "./tsconfig.json",
  "include": ["vue-defaults.vue", "usage-bad.vue"]
}
JSON
if ! out=$(cd "$work/vue-defaults" && vue_tsc --noEmit -p tsconfig.json 2>&1); then
  echo "vue defaults: a valid usage of withDefaults does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "vue defaults: withDefaults + valid usage accepted (exit 0)"
fi
if (cd "$work/vue-defaults" && vue_tsc --noEmit -p tsconfig-bad.json) >"$work/vue-defaults/bad.log" 2>&1; then
  echo "vue defaults: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/vue-defaults/bad.log")
  echo "vue defaults: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "vue defaults: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/vue-defaults/bad.log" >&2
    status=1
  fi
fi

# --- Layout C: Svelte .svelte with lang="ts" + .d.ts (svelte-check) ---------------
mkdir -p "$work/svelte"
if ! "$bin" -t svelte --emit-types --out-dir "$work/svelte" "$typed_target_fixture"; then
  echo "emitting the svelte profile failed" >&2
  exit 1
fi
for f in profile.svelte profile.d.ts; do
  [ -f "$work/svelte/$f" ] || { echo "svelte: missing $f" >&2; status=1; }
done
cat >"$work/svelte/usage.svelte" <<'SVELTE'
<script lang="ts">
import Profile from "./profile.svelte";
</script>

<Profile name="Ada" age={3} active={true} level="pro" tags={["a", "b"]} onSave={(value) => value.toUpperCase()} />
<Profile name="Grace" active={false} level="basic" tags={[]} onSave={() => {}} />
SVELTE
cat >"$work/svelte/usage-bad.svelte" <<'SVELTE'
<script lang="ts">
import Profile from "./profile.svelte";
</script>

<Profile name={42} age="old" active="yes" level="std" tags={[1]} onSave={() => {}} />
SVELTE
cat >"$work/svelte/sidecar-usage.ts" <<'TS'
import Profile from "./profile";

const ok = new Profile({
  target: null as unknown as Element,
  props: {
    name: "Ada",
    age: 3,
    active: true,
    level: "pro",
    tags: ["a"],
    onSave: (value: string) => value.toUpperCase(),
  },
});
ok.$set({ name: "New" });
ok.$destroy();
TS
cat >"$work/svelte/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "include": ["profile.svelte", "usage.svelte"]
}
JSON
cat >"$work/svelte/tsconfig-bad.json" <<'JSON'
{
  "extends": "./tsconfig.json",
  "include": ["profile.svelte", "usage-bad.svelte"]
}
JSON
cat >"$work/svelte/tsconfig-sidecar.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true,
    "lib": ["esnext", "dom"]
  },
  "files": ["profile.d.ts", "sidecar-usage.ts"]
}
JSON

if ! out=$(cd "$work/svelte" && svelte_check --tsconfig tsconfig.json --output machine 2>&1); then
  echo "svelte: a valid usage of the emitted .svelte does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "svelte: .svelte lang=ts + valid usage accepted (exit 0)"
fi
if (cd "$work/svelte" && svelte_check --tsconfig tsconfig-bad.json --output machine) >"$work/svelte/bad.log" 2>&1; then
  echo "svelte: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'ERROR .*is not assignable to type' "$work/svelte/bad.log")
  echo "svelte: wrong prop usage rejected with $count type error(s)"
  if [ "$count" -eq 0 ]; then
    echo "svelte: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/svelte/bad.log" >&2
    status=1
  fi
fi
if ! out=$(tsc --noEmit --strict -p "$work/svelte/tsconfig-sidecar.json" 2>&1); then
  echo "svelte: the emitted .d.ts does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "svelte: .d.ts sidecar accepted (exit 0)"
fi

# --- Layout C: Angular .ts with typed @Input() + .d.ts (tsc) ----------------------
mkdir -p "$work/angular" "$work/angular-sidecar"
if ! "$bin" -t angular --emit-types --out-dir "$work/angular" "$typed_target_fixture"; then
  echo "emitting the angular profile failed" >&2
  exit 1
fi
for f in profile.ts profile.d.ts; do
  [ -f "$work/angular/$f" ] || { echo "angular: missing $f" >&2; status=1; }
done
grep -q '@Input() name!: string;' "$work/angular/profile.ts" || {
  echo "angular: generated class does not type its @Input() fields" >&2
  status=1
}
cp "$work/angular/profile.d.ts" "$work/angular-sidecar/profile-d.d.ts"
# The sidecar must not promise callback props or children the emitted Angular class
# does not have: onSave is an @Output() EventEmitter and children is not a member.
if grep -qE '^[[:space:]]*(onSave|children)\??:' "$work/angular-sidecar/profile-d.d.ts"; then
  echo "angular: sidecar declares an @Output or children as a class member:" >&2
  cat "$work/angular-sidecar/profile-d.d.ts" >&2
  status=1
fi
if grep -qF '(...args: any[]) => any' "$work/angular-sidecar/profile-d.d.ts"; then
  echo "angular: sidecar still declares an untyped callback prop:" >&2
  status=1
fi
cat >"$work/angular/usage.ts" <<'TS'
import Profile from "./profile";

const profile = new Profile();
profile.name = "Ada";
profile.age = 3;
profile.active = true;
profile.level = "pro";
profile.tags = ["a", "b"];
profile.onSave.emit("done");
export { profile };
TS
cat >"$work/angular/usage-bad.ts" <<'TS'
import Profile from "./profile";

const profile = new Profile();
profile.name = 42;
profile.age = "old";
profile.active = "yes";
profile.level = "std";
profile.tags = [1];
export { profile };
TS
cat >"$work/angular/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true,
    "experimentalDecorators": true,
    "useDefineForClassFields": false,
    "lib": ["esnext", "dom"]
  },
  "include": ["profile.ts", "usage.ts"]
}
JSON
cat >"$work/angular/tsconfig-bad.json" <<'JSON'
{
  "extends": "./tsconfig.json",
  "include": ["profile.ts", "usage-bad.ts"]
}
JSON
cat >"$work/angular-sidecar/sidecar-usage.ts" <<'TS'
import Profile from "./profile-d";
import type { ProfileProps } from "./profile-d";

const props: ProfileProps = {
  name: "Ada",
  age: 3,
  active: true,
  level: "pro",
  tags: ["a"],
};
const profile: Profile = new Profile();
profile.name = props.name;
profile.age = props.age;
export { profile };
TS
cat >"$work/angular-sidecar/sidecar-usage-bad.ts" <<'TS'
import Profile from "./profile-d";
import type { ProfileProps } from "./profile-d";

const props: ProfileProps = {
  name: 42,
  age: "old",
  active: "yes",
  level: "std",
  tags: [1],
};
const profile: Profile = new Profile();
profile.name = 42;
export { props, profile };
TS
cat >"$work/angular-sidecar/tsconfig.json" <<'JSON'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "skipLibCheck": true
  },
  "include": ["sidecar-usage.ts"]
}
JSON
cat >"$work/angular-sidecar/tsconfig-bad.json" <<'JSON'
{
  "extends": "./tsconfig.json",
  "include": ["sidecar-usage-bad.ts"]
}
JSON

if ! out=$(cd "$work/angular" && tsc --noEmit --strict -p tsconfig.json 2>&1); then
  echo "angular: a valid usage of the emitted .ts does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "angular: typed @Input() class + valid usage accepted (exit 0)"
fi
if (cd "$work/angular" && tsc --noEmit --strict -p tsconfig-bad.json) >"$work/angular/bad.log" 2>&1; then
  echo "angular: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/angular/bad.log")
  echo "angular: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "angular: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/angular/bad.log" >&2
    status=1
  fi
fi
if ! out=$(cd "$work/angular-sidecar" && tsc --noEmit --strict -p tsconfig.json 2>&1); then
  echo "angular: the emitted .d.ts does not type-check:" >&2
  printf '%s\n' "$out" >&2
  status=1
else
  echo "angular: .d.ts sidecar accepted (exit 0)"
fi
if (cd "$work/angular-sidecar" && tsc --noEmit --strict -p tsconfig-bad.json) >"$work/angular-sidecar/bad.log" 2>&1; then
  echo "angular sidecar: wrong prop usage type-checks: the declarations are not real types" >&2
  status=1
else
  count=$(grep -c 'error TS2322' "$work/angular-sidecar/bad.log")
  echo "angular sidecar: wrong prop usage rejected with $count TS2322 error(s)"
  if [ "$count" -eq 0 ]; then
    echo "angular sidecar: the wrong-usage failure is not a prop type error:" >&2
    cat "$work/angular-sidecar/bad.log" >&2
    status=1
  fi
fi

if [ "$status" -ne 0 ]; then
  echo "type declarations are not valid" >&2
  exit 1
fi
echo "prop-type declarations type-check for react, solid, vue, svelte, angular (tsc, vue-tsc, svelte-check)"
