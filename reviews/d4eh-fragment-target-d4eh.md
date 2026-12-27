# Review d4eh fragment-target-d4eh

- lane: feat/fragment-target-d4eh → not merged
- range: git diff main...feat/fragment-target-d4eh      (files touched: 17: crates/core/src/codegen/{alpine,angular,liquid,lit,marko,mitosis,preact,qwik,react,react_native,solid,stencil,svelte,template,vue,webcomponent}.rs, testdata/challenges/fragment-keyed.lite.tsx; tip 07be1a4, commits 8378c4d, e786e35, 453208c)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T05:00Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/fragment-target-d4eh` at HEAD 07be1a4 with `./scripts/check.sh`; `CARGO_TARGET_DIR` unset. `git status --porcelain=v1` empty before and after (only ignored `.codegraph/` and `target/` present). `git diff main -- testdata/golden testdata/components` is empty (byte-identical to main). Branch diff vs main touches no wasm/.source artifact files; wasm step 4 NOTE is the expected off-main stale bundled component.

| step | command | result |
|---|---|---|
| build | `cargo build --workspace --locked --bins` (step 0/6) | ok |
| test | `cargo test --workspace` (step 1/6) | 219 tests, 219 pass, 0 fail, 0 ignored |
| clippy | `./scripts/clippy.sh` (step 2/6) | ok, 0 warnings with -D warnings |
| goldens | `python3 scripts/compare.py` (step 3/6) | 36/36 identical (IR/react/svelte/vue/html/solid × button/counter/form/list/repro/slots) |
| wasm | `./scripts/check-python-component.sh --source-only` (step 4/6) | ok — NOTE: bundled component is older than this branch's core (expected off main; refreshed on main by release) |
| local-paths | `python3 scripts/check-no-local-paths.py` (step 5/6) | ok, no machine-local absolute paths in 60 published files |

`./scripts/check.sh` ended with `GREEN — mergeable.`

## Acceptance (from the bean)

- [x] No target emits a literal `<Fragment>` — ran the built `target/debug/mitosis-rs -t <target>` CLI on `testdata/challenges/fragment-keyed.lite.tsx` across all 21 targets (react, svelte, vue, html, solid, angular, qwik, stencil, lit, alpine, customElement, liquid, marko, mitosis, preact, reactNative, rsc, swift, taro, template, webcomponent): 0 `<Fragment` tags and 0 `<my-fragment` tags in every output. Qwik/Stencil/Preact/Mitosis still import the `Fragment` identifier only.
- [x] Keyed fragments keep their key where the target has a concept — verified fixture CLI output: React `<span key={`key-${option}`}>`, Preact `<span key={`key-${option}`}>`, Solid `<span key={`key-${option}`}>`, Svelte `{#each items as option (`key-${option}`)}`, Vue `<span :key="`key-${option}`">` (compat unit test asserts `<template :key="`key-${option}`" v-for=...>` valid expression without state prefix), Angular `*ngFor="let option of items; trackBy: trackByOption0"` with `trackByOption0` returning `` `key-${option}` ``, React Native `<View key={`key-${option}`}>` under `<View>` wrapper, key appears exactly once. Also preserved in Qwik/Stencil/Alpine/Marko/Mitosis/RSC/Taro. Target limitations remain as documented: Lit has no loop key (IR gap comment), html/customElement/webcomponent/liquid/template/swift have no key concept.
- [x] React Native fix (453208c) — `react_native.rs` now attaches the Fragment key to a single rendered child (`<View key={`key-${option}`}>`), falls back to keyed `<React.Fragment key={...}>` for keyed multi-child (verified with a two-child fixture: `<React.Fragment key={`k-${item}`}>` inside the For), and leaves unkeyed fragments unchanged (`<>`/child behavior, asserted by `unkeyed_fragment_behavior_is_unchanged`). Tests `keyed_fragment_keeps_key_on_rendered_child` and `unkeyed_fragment_behavior_is_unchanged` added and pass in both compat and modern.
- [x] Angular renders Fragment children in place and keeps key — fixture emits `<ng-container *ngFor=... trackBy: trackByOption0><span>{{option}}</span></ng-container>` with `trackByOption0` returning the key; inline `<p><Fragment>...</Fragment></p>` unit test passes.
- [x] Fixture and per-target tests — `testdata/challenges/fragment-keyed.lite.tsx` exercised by unit tests across angular, vue, react, preact, solid, svelte, qwik, stencil, alpine, liquid, marko, mitosis, template, lit, including lit's all-targets compat+modern sweep; 219 tests pass.
- [~] `docs/content/JSX-LITE.md` Fragment row — unchanged in this lane; coordinator-owned after merge per task note, not failed.
- [x] Gate green — all 6 steps measured above, 219/219 tests, 36/36 goldens, only expected off-main wasm NOTE.
- [x] Scope respected — branch diff is 16 `crates/core/src/codegen/*.rs` files limited to Fragment/key rendering plus the fragment-keyed fixture; 453208c touches only `react_native.rs`; no builder/ir/docs/.beans/scripts/check.sh/goldens/components edits; goldens and components byte-identical to main.

## Findings

- P1: None.
- P2: None remaining — prior literal `<Fragment>` emissions (qwik/stencil/alpine/liquid/marko/mitosis/template and others) are gone; React/Preact keyed Fragment keys are attached to the rendered element; React Native 453208c transfers the key to the single child and uses keyed `React.Fragment` for multi-child.
- P3: Pre-existing non-key target limitations, not regressions: Lit cannot carry loop keys (emits explicit IR gap comment), Swift uses `ForEach(..., id: \.self)` and has no key concept, and html/customElement/webcomponent/liquid/template have no keyed-loop concept. Optional follow-up beans.
- P3: `docs/content/JSX-LITE.md` Fragment row remains stale (`partial`, mentions literal Angular `<Fragment>` and Vue compat original key expression); coordinator-owned after merge per instruction, update to supported with Angular in-place + Vue compat key wording.

## VERDICT: pass

All 21 targets emit no literal `<Fragment>`, keyed Fragment keys are preserved wherever the target has a key concept (including React Native's single-child transfer and multi-child keyed Fragment fallback), scope is clean with unchanged goldens, and the full 6-step gate is green.
