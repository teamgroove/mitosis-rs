# Review ulv4 css-media-ulv4

- lane: feat/css-media-ulv4 → merged into main as 3f87205
- range: git diff main...feat/css-media-ulv4 (before merge; feature commits b4303a5, 1e33c6b)      (files touched: 19)
- reviewer: fresh general subagent session, read-only except this file
- date: 2026-12-27T01:15Z

Re-review after the first fail; the coordinator separately ran the main gate on 3f87205 (build/test/clippy/goldens green).

## Gate, run by the reviewer itself

Run in the lane worktree at 8dc4e0e (crate tree identical to 3f87205).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 110 tests, 110 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

## Acceptance (from the bean)

- [x] Fixture with a media query produces valid CSS/JS per target (checked by eye and by the golden comparison where a golden exists) — `testdata/challenges/media-query.lite.tsx` emits real `@media (max-width: 500px)` blocks in 19 targets (react, solid, svelte, vue, html, angular, qwik, stencil, lit, preact, rsc, alpine, liquid, marko, mitosis, taro, template, webcomponent, customElement); `media-query-dynamic.lite.tsx` gives React/Solid one merged `className`/`class` plus `style={{ color: props.color }}`; reactNative strips nested media blocks while keeping flat styles; Swift emits no CSS at all (pre-existing). Existing goldens are 36/36 unchanged; no golden exists for the new challenge fixtures. Non-React/Solid caveats are P3 below.
- [ ] `docs/content/JSX-LITE.md` row `css` moves from partial to supported (or names the target that still cannot) — deferred to the coordinator by the lane spec; on the lane commit `docs/content/JSX-LITE.md:551` still says partial with the old mangled-key description (P3).
- [x] `scripts/check.sh` green — reviewer ran `./scripts/check.sh` at 8dc4e0e, which printed `GREEN` with the gate numbers above.

## Findings

No P1/P2 findings: both P2s from the first review are fixed in 1e33c6b and covered by `dynamic_class_binding_merges_into_one_attribute`, `static_class_merges_with_generated_class`, `media_query_keeps_dynamic_css_as_inline_style`, `flat_dynamic_css_stays_inline_expression` and `media_query_compiles_in_all_css_targets` in `crates/core/src/codegen/css.rs`.

- P3: Documentation row still pending. `docs/content/JSX-LITE.md:551` still marks `css` as partial and describes the pre-fix failure; per the lane spec the coordinator updates this after merge. It should say media queries compile for the CSS targets, name React Native as unable to express media queries (strips nested media blocks, keeps flat styles), and ideally note Swift emits no CSS at all (pre-existing).
- P3: Automated coverage does not test the new fixtures or Swift. `media_query_compiles_in_all_css_targets` (`crates/core/src/codegen/css.rs:892-940`) builds an in-memory IR component and checks substrings for 19 targets plus reactNative's absence of `@media`, but omits Swift and never compiles `testdata/challenges/media-query.lite.tsx` or `media-query-dynamic.lite.tsx` (neither fixture is referenced by tests or scripts, only by docs/specs). The dynamic fixture's output for non-React/Solid targets is therefore unasserted.
- P3: Dynamic CSS values still become literal CSS in non-React/Solid stylesheet targets. With `media-query-dynamic.lite.tsx`, Svelte, Vue, html, Angular, Qwik, Stencil, Lit, Alpine, Liquid, Marko, template and WebComponent emit `color: props.color;` inside the stylesheet, which is invalid CSS and loses the expression. This is pre-existing for flat dynamic css (the old per-target parsers emitted raw values too) and was not introduced by the React/Solid hoisting fix, but the new fixture exposes it; a follow-up bean should track it.
- P3: Duplicate `class` attributes remain for other targets with media css plus a dynamic class binding. Svelte emits `<div class="div" class={cls}>`, Qwik `<div class="div-MediaDynamic" class={props.cls}>`, and Stencil/Liquid/Marko/template similarly duplicate the attribute; React and Solid now merge into one attribute as required, so this is a pre-existing limitation in the other targets and outside the React/Solid fix.
- P3: Dynamic values inside a nested media block are silently dropped. `parse_hoist_style` discards `_nested_dynamic` at `crates/core/src/codegen/css.rs:261`, so `'@media (...)': { color: props.color }` contributes nothing to the generated stylesheet with no warning or fallback; CSS cannot express runtime values inside a static media block, so this should be documented or rejected explicitly in a follow-up.

## VERDICT: pass

The lane compiles static media queries into valid CSS/JS across the CSS targets, preserves dynamic class and style values in React/Solid, and passes the full gate with goldens byte-identical; the remaining items are documentation/coverage gaps and pre-existing non-React/Solid limitations recorded above as P3s.
