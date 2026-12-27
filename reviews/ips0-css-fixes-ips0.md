# Review ips0 css-fixes-ips0

- lane: feat/css-fixes-ips0 → not merged
- range: git diff main...feat/css-fixes-ips0      (files touched: 13)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T02:00Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/css-fixes-ips0`; worktree `git status --short` was empty before and after. `testdata/golden` and `testdata/components` are unchanged vs main (`git diff main --quiet -- testdata/golden testdata/components` ok).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 114 tests, 114 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` ended GREEN — mergeable.

## Acceptance (from the bean)

- [x] ips0 (nested-media dynamic values not silently dropped): `parse_level_with_dynamic` in `crates/core/src/codegen/css.rs` now hoists nested dynamic declarations to class-scoped inline custom properties (`--<class>-dyn-N: expr`) and references them in the block (`color: var(--<class>-dyn-N);`). Regression test `nested_dynamic_media_value_is_preserved_via_custom_property` covers hoisting + React/Solid. Manually generated a component with dynamic `color` inside `@media` for all 21 TARGETS: react/svelte/vue/html/solid/angular/qwik/stencil/lit/alpine/marko/template/webcomponent emit the custom property + `var(...)`; liquid omits dynamic style bindings and swift ignores css (named reasons still need docs wording).
- [x] r4ua (merged dynamic class nullish guard): `merge_generated_class` emits `"<classes> " + ((<expr>) ?? "")`; updated React/Solid unit assertions and verified svelte/vue/angular/qwik/stencil/lit/alpine/marko/template/webcomponent/html outputs contain the `?? ""` guard and no literal undefined/null token.
- [ ] pjt6 (non-React/Solid duplicate class + dynamic CSS literals): duplicate class attributes removed and no stylesheet contains `color: props.color;` across modern/compat outputs for all targets; shared merge and inline style/CSS-string routing works for svelte/vue/html/qwik/stencil/lit/marko/template/webcomponent, Liquid omits dynamic values. However, Angular output for `media-query-dynamic` is invalid (missing `@Input() color`, see P1), and Alpine drops the child span's dynamic CSS because its collector returns before recursing (see P2). These are actual emitted output defects in claimed targets, not just missing docs.
- [x] vc73 (fixture assertions): `media_query_fixtures_cover_all_targets_including_swift` includes both `testdata/challenges/media-query.lite.tsx` and `media-query-dynamic.lite.tsx`, loops all TARGETS in modern+compat, asserts no mangled media key, no `color: props.color;`, `class=` count <= 1, and pins Swift (`struct MediaBox`/`MediaDynamic`, no `@media`, no `props.color`). Assertions are too weak to catch P1/P2 (see P3).

## Findings

- P1: `crates/core/src/codegen/angular.rs` — `collect_props(component)` runs at line 1251 before `collect_css_node` adds the dynamic `style` binding at line 1262, and `collect_props_from_node` skips the `css` binding. Generated Angular output for `testdata/challenges/media-query-dynamic.lite.tsx` (modern and compat) renders `[ngStyle]="{ color: color }"` on both div and span but the class only declares `@Input() cls;`; `color` is never declared. This is a new regression from moving dynamic CSS into inline style bindings and makes Angular components with style-only props fail template type-check/compile. Fix by collecting CSS first or including merged dynamic style prop refs when collecting inputs; add an assertion for `@Input() color`.
- P2: `crates/core/src/codegen/alpine.rs:159` (and `liquid.rs:116`) — `collect_css_node` returns immediately after handling a node that has a `css` binding, so descendants are never visited. For `media-query-dynamic.lite.tsx`, Alpine emits the root `x-bind:style="{ color: color }"` but the inner `<span css={{ color: props.color }}>` is emitted as plain `<span>Label</span>` and its dynamic style binding is silently lost; Liquid likewise drops child css (and all dynamic style values, which has a named reason only for dynamic values, not static child css). Remove the early return and recurse into children; this also matches the lane's own claim that Alpine moves dynamic CSS to inline style bindings.
- P3: Fixture coverage (`crates/core/src/codegen/css.rs` tests) only asserts the absence of `color: props.color;` and `class=` count <= 1 for most targets; it does not assert that each target actually contains an inline style binding/custom property or that Angular declares the required `@Input`. Tightening these assertions would have caught P1/P2. Also note pre-existing compat-mode rendering quirks remain outside this lane's claims: lit compat emits `class={"div " + ...}` (literal braces, not `${...}`) via the untouched compat renderer, and vue compat uses `props.cls`/`props.color` plus the original diagnostic line.
- Docs wording recommendation (coordinator-owned, not failing this lane): document that nested dynamic declarations inside media/conditional blocks are preserved via class-scoped inline CSS custom properties (`--<class>-dyn-N`) referenced by the block; merged generated classes use a `?? ""` guard; non-React/Solid targets move dynamic CSS declarations to inline style bindings/CSS template strings; Liquid omits dynamic style bindings and Swift ignores CSS. After P1/P2 are fixed, document that Angular emits `@Input` declarations for props referenced only by dynamic style and that Alpine/Liquid recurse into child CSS nodes.

## VERDICT: fail

Gate is green and goldens are intact, but Angular drops the required `@Input` for dynamic-style-only props and Alpine silently drops nested child dynamic CSS, both violating the pjt6 emission criteria.
