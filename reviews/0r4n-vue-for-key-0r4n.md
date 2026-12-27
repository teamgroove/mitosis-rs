# Review 0r4n vue-for-key-0r4n

- lane: feat/vue-for-key-0r4n → not merged
- range: git diff main...feat/vue-for-key-0r4n      (files touched: 1)
- reviewer: fresh general subagent, fresh context, read-only (except this review artifact)
- date: 2026-12-27T02:30Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 139 tests, 139 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 identical |

Full chain `./scripts/check.sh` in `/home/agents/workspace/projects/mitosis-rs-wt/vue-for-key-0r4n` exited 0 (`GREEN — mergeable.`). `git status` before and after was clean; no untracked artifacts.

## Acceptance (from the bean)

- [x] Vue For key is on the rendered child element in Vue 3 standard mode, not the `<template>` wrapper — `./target/debug/mitosis-rs testdata/challenges/for-key.lite.tsx -t vue` emits `<template v-for="(item, index) in items"><li :key="item.id">{{ item.name }}</li></template>`; unit test `modern_for_key_is_placed_on_rendered_child` also asserts absence of `<template :key=`.
- [x] Fragment child key portability likewise — compiling a Fragment-keyed challenge (`<Fragment key={`key-${option}`}><span>...`) emits `<span :key="`key-${option}`">{{ option }}</span>` inside the unkeyed `<template v-for>`; unit test `modern_fragment_key_is_portable_to_rendered_child` covers it.
- [x] Template-literal key expressions valid (no lost braces) — actual output preserves backticks and `${...}`; manual check with nested `props.prefix`/template-literal keys and Fragment key retained interpolation braces; unit test asserts `` :key="`key-${option}`" ``.
- [x] Existing `--compat` output and recorded goldens stay byte-identical — `git diff main...feat/vue-for-key-0r4n -- testdata/golden testdata/components` is empty; compare.py reports 36/36 identical; direct `--compat` output for for-key matches the main-branch binary byte-for-byte (`cmp` exit 0) and still emits `<template :key="index" v-for="...">`.
- [x] Scope: only `crates/core/src/codegen/vue.rs` (For/key functions + unit tests in that file) — diff is 1 file, 319 insertions / 19 deletions; no docs, `.beans`, scripts, or golden edits; no artifacts or secrets.
- [x] Gate `./scripts/check.sh` green — build, 139/139 tests, clippy 0 warnings, 36/36 goldens, exit 0.

## Findings

- None. (Note: repository `main` has pre-existing uncommitted harness/doc changes, outside this lane's diff; lane worktree itself is clean.)

## VERDICT: pass

Standard-mode Vue key placement, Fragment key portability, template-literal expressions, compat byte-identity, scope, tests, and the full gate all verified green by the reviewer.
