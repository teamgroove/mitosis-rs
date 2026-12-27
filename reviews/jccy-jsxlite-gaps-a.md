# Review jccy jsxlite-gaps-a

> **Nachtrag / retrospective artifact.** This review was written on **2026-12-27T01:20Z (UTC)**,
> after the lane had already been merged, because the review-artifact rule was introduced later
> in the repository history. It is not a pre-merge approval; it records a retroactive verification
> of the merged commit range on main.

- lane: feat/jsxlite-gaps-a → merged into main as 33c5ccd
- range: git diff 33c5ccd^1 33c5ccd (feature commits 8391342, 1d2c7bb, e059f3f, 9b07265, 2b807ef; tip e1f6969)      (files touched: 15)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T01:20Z

Files touched: `crates/core/src/builder/mod.rs`, `crates/core/src/codegen/{angular,lit,react,rsc,solid,svelte,vue}.rs`,
`crates/cli/src/cli.rs`, `crates/core/src/lib.rs` (the last two only to keep `For key` out of `--compat`),
`docs/content/JSX-LITE.md`, and new fixtures `testdata/challenges/{for-key,hook-oninit,meta-usemetadata,show-else}.lite.tsx`
(+586/-45). No golden, `testdata/components/list.lite.tsx` diff (0 lines).

## Gate, run by the reviewer itself

Run in the main checkout at `/home/agents/workspace/projects/mitosis-rs` (HEAD `e8d0c34`) via
`./scripts/check.sh`. Main has unrelated pre-existing uncommitted docs/scripts changes; they were
left untouched.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 110 tests, 110 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` printed `GREEN — mergeable.` (also step 4/4: no machine-local paths in 121
published files).

## Acceptance (from the bean)

- [x] `onInit` emitted in React, Vue, Svelte, Solid and Angular — `testdata/challenges/hook-oninit.lite.tsx` with `target/debug/mitosis-rs`: React emits `useEffect(..., [])`, Vue `mounted()`, Svelte and Solid `onMount(...)`, Angular `ngOnInit()`. `collect_hooks` routes `onInit` into the same IR hook slot as `onMount` (`crates/core/src/builder/mod.rs:1128-1149`), so every target that emits `onMount` emits it.
- [x] `useMetadata` in IR `meta` and Lit/RSC — `--emit-ir testdata/challenges/meta-usemetadata.lite.tsx` has `meta.useMetadata` with top-level `qwik`, `tagName`, `rsc.componentType: "server"`, `team` and in-body `variant` merged; Lit emits `@customElement("x-meta-card")`; RSC strips the server component's hook and omits `"use client"` (`rsc.rs:30-58`; `use_metadata_server_component_skips_directive` and `use_metadata_tag_name_sets_custom_element` tests).
- [x] `Show else` fallback — `show-else.lite.tsx` emits the fallback in React (`props.ok ? … : …`), Vue (`v-else`), Svelte (`{:else}`), Solid (`<Show fallback=...>`) and Angular (`*ngIf="!(ok)"`). `build_element`/`collect_show_else_attr` populate `meta.else`.
- [x] `For key` standard-mode emission and `--compat` drop — standard mode emits `key={item.id}` in React/Solid, `{#each items as item (item.id)}` in Svelte, `:key="item.id"` in Vue, and `trackByItem0` in Angular. `--compat` IR has 0 `"key"` entries and React/Svelte/Solid/Angular drop the key; CLI routes `--compat` through `build_compat`. Existing goldens 36/36 byte-identical and `list.lite.tsx` unchanged.
- [x] `docs/content/JSX-LITE.md` rows for the four features are `supported` on main (`onInit`, `useMetadata`, `Show`, `For`); bean closures `jccy`, `8r7i`, `y1fk`, `kqlh` are `completed`. Main counts are 11 supported / 6 partial / 3 missing rather than 12/5/3 — see P3 below.
- [x] `scripts/check.sh` green — gate table above, run by the reviewer on main.

## Findings

- P3: Vue `For key` is emitted on the `<template :key="item.id" v-for=(...)>` wrapper instead of the rendered `<li>` child (`crates/core/src/codegen/vue.rs:926`). This follows the pre-existing Vue codegen pattern and is not a regression introduced by this lane; tracked as bean `mitosis-rs-0r4n` (todo, low).
- P3: Docs counts are stale on main after the later ulv4 merge (`3f87205`): `docs/content/JSX-LITE.md` ends with `Counts: 11 supported, 6 partial, 3 missing (20 features)` and still describes `css` as partial with mangled media-query rules, although ulv4's review recorded that the coordinator would update the `css` row after merge. Expected after marking `css` supported: 12 supported, 5 partial, 3 missing. The four gaps-a rows themselves are correct.
- P3: The four new challenge fixtures (`for-key`, `hook-oninit`, `meta-usemetadata`, `show-else`) are referenced only by `docs/content/JSX-LITE.md`; no test or script references them, so the golden gate does not exercise them (Lit/RSC metadata have unit tests, and builder/codegen unit tests cover parts of the behavior).

## VERDICT: pass

The merged lane implements all four JSX-Lite gaps (onInit, useMetadata, Show else, For key with compat gating), keeps existing goldens byte-identical, and passes the full main gate with 110 tests and 36/36 goldens identical; the only findings are P3 documentation drift, the tracked Vue template-key limitation, and fixture test coverage.
