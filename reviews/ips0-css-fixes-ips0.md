# Review ips0 css-fixes-ips0

- lane: feat/css-fixes-ips0 → not merged
- range: git diff main...feat/css-fixes-ips0      (files touched: 14)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T02:10Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/css-fixes-ips0`; worktree `git status --short` was empty before and after. `testdata/golden` and `testdata/components` are unchanged vs main (`git diff main --quiet -- testdata/golden testdata/components` ok). Tip reviewed: `a2e7146` (includes fix commit `1417ff7` and merges of main).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 137 tests, 137 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` ended GREEN — mergeable.

## Acceptance (from the bean)

- [x] ips0 (nested-media dynamic values not silently dropped): `parse_level_with_dynamic` in `crates/core/src/codegen/css.rs` hoists nested dynamic declarations to class-scoped inline custom properties (`--<class>-dyn-N: expr`) referenced in the block (`color: var(--<class>-dyn-N);`). Regression test `nested_dynamic_media_value_is_preserved_via_custom_property` covers hoisting + React/Solid. Verified React/Solid/modern targets preserve the custom property + `var(...)` and nested media/value handling; Liquid omits dynamic style bindings and Swift ignores CSS as documented limitations.
- [x] r4ua (merged dynamic class nullish guard): `merge_generated_class` emits `"<classes> " + ((<expr>) ?? "")`; updated React/Solid unit assertions and verified modern/compat outputs across claimed targets contain the `?? ""` guard with no literal undefined/null token.
- [x] pjt6 (non-React/Solid duplicate class + dynamic CSS literals, Angular/Alpine/Liquid regressions): duplicate class attributes removed and no stylesheet contains `color: props.color;` across modern/compat outputs for claimed targets. Angular output now declares `@Input() color;` and `@Input() cls;` (verified generated `media-query-dynamic` and `media-query-nested`: root and child `[ngStyle]="{ color: color }"` with both inputs). Alpine now recurses and emits inner `x-bind:style="{ color: color }"` on the child `<span>` (plus static `.span` block from nested fixture). Liquid recurses and preserves child static CSS (nested fixture emits `<span class="span">` and `.span { font-weight: bold; }`) while omitting dynamic bindings. Shared merge/inline style routing works for svelte/vue/html/qwik/stencil/lit/marko/template/webcomponent.
- [x] vc73 (fixture assertions strengthened): `media_query_fixtures_cover_all_targets_including_swift` now includes `media-query.lite.tsx`, `media-query-dynamic.lite.tsx` and `media-query-nested.lite.tsx`, loops all TARGETS modern+compat, asserts no mangled media key, no `color: props.color;`, `class=` count <= 1, per-target dynamic style marker counts (>=2 for both root and child bindings), Angular `@Input() cls;`/`@Input() color;`, Liquid no `style=`, and Swift `struct MediaBox`/`MediaDynamic` with no `@media`/`props.color`. Added `child_css_survives_recursive_collection_in_alpine_and_liquid` asserts Alpine `x-bind:style="{ color: color }"` and media block, and Liquid `.span {`, `font-weight: bold;`, `@media`, and no `color: props.color`. These assertions would catch regressions of P1/P2.

## Findings

- P1 — resolved: `crates/core/src/codegen/angular.rs` now clones the component and runs `collect_css_node` into a precollected css block list before `collect_props`, passing the populated `css_blocks` into `Ctx`; generated `media-query-dynamic` and `media-query-nested` output (modern) declares `@Input() color;` alongside `@Input() cls;` and emits `[ngStyle]="{ color: color }"` on root and child. Regression test asserts both inputs and inline binding count.
- P2 — resolved: `crates/core/src/codegen/alpine.rs` and `liquid.rs` early returns removed from `collect_css_node`; children are now visited recursively. Verified Alpine `media-query-dynamic` emits root and inner `<span x-bind:style="{ color: color }">`, and `media-query-nested` emits inner `<span class="span" x-bind:style="{ color: color }">`; Liquid `media-query-nested` preserves child `.span { font-weight: bold; }` static CSS. New test `child_css_survives_recursive_collection_in_alpine_and_liquid` guards both.
- P3 — resolved: fixture assertions in `crates/core/src/codegen/css.rs` now pin per-target dynamic style bindings/custom properties, Angular input declarations, Liquid no-style behavior, and nested child static CSS, so the previous P1/P2 defects would fail tests.
- Remaining limitations (unchanged, documented): Liquid omits dynamic style bindings; Swift ignores CSS; pre-existing compat-mode rendering quirks in solid/reactNative remain outside this lane's edits. Docs wording recommendation (coordinator-owned, not failing this lane): document nested dynamic media values via `--<class>-dyn-N` custom properties, `?? ""` merged-class guard, non-React/Solid inline style/CSS-string routing, Angular `@Input` declarations for dynamic-style-only props, Alpine/Liquid recursion into child CSS, Liquid omitting dynamic bindings, and Swift ignoring CSS.
- Scope verified: only the 13 allowed `crates/core/src/codegen/` style-emission files plus `testdata/challenges/media-query-nested.lite.tsx` changed vs main; no builder/ir/mod.rs/react/solid/docs/.beans/scripts/goldens/components changes; goldens byte-identical.

## VERDICT: pass

All prior P1/P2/P3 defects are fixed with regression coverage, scope and goldens are intact, and the reviewer-run gate is green (137/137 tests, clippy 0 warnings, 36/36 goldens).
