# Review 4mh7 use-style-4mh7

- lane: feat/use-style-4mh7 → not merged
- range: git diff main...feat/use-style-4mh7      (files touched: 7)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T03:10Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-style-4mh7` on tip `0cde04b` (feature commit `841a062`).

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 172 tests, 172 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 comparisons identical (6 IR + 30 target outputs across react/svelte/vue/html/solid) |

`./scripts/check.sh` exited 0 with `GREEN — mergeable.` `git status --short` was empty before and after the gate.

## Acceptance (from the bean)

- [x] Lit emits useStyle — modern emits `static styles = css\`...\`` with `css` imported (verified default output for `use-style.lite.tsx` and `use-style-combined.lite.tsx`); compat emits `<style>...</style>` inside `html` (verified with `--compat`); combined fixture keeps static `.div` padding rule beside `.card` useStyle rule and keeps dynamic color inline. Unit test `lit::tests::use_style_emits_raw_css_in_modern_and_compat` passes.
- [x] Alpine emits useStyle — output has a `<style>` block containing both the fixture's static css rule and the raw `.card { border: 1px solid black; }` rule; dynamic color stays in `x-bind:style`. Simple `use-style.lite.tsx` also emits `<style>button {...}</style>`. Unit test passes.
- [x] Liquid emits useStyle static rules and omits dynamic css-prop values — output has `<style>` with `.div { padding: 4px; }` and `.card { border: 1px solid black; }`; dynamic `color: props.color` is absent; simple fixture emits `<style>button {...}</style>`. Unit test passes.
- [x] Marko emits useStyle — output has `style { .div-<hash> { padding: 4px; } .card { border: 1px solid black; } }`; dynamic color remains an inline `style=({ color: input.color })`; simple fixture emits `style { button {...} }`. Unit test passes.
- [x] template emits useStyle — output has `<style>.div { padding: 4px; } .card { border: 1px solid black; }</style>` appended to returned markup and inline `${props.color}` retained; simple fixture emits `<style>button {...}</style>`. Unit test passes.
- [x] mitosis passthrough keeps useStyle — output imports `useStyle` from `../..` and emits ``useStyle(`.card {\n  border: 1px solid black;\n}`);`` while retaining the `css={{...}}` prop; generated output re-parses through `crate::build` in the test. Unit test passes.
- [x] React Native / Swift no CSS model — compiled both fixtures for reactNative and swift; neither emits the useStyle stylesheet (RN keeps inline dynamic style, Swift has no CSS), matching the documented target limitation in the bean.
- [x] Fixture and unit tests added — `testdata/challenges/use-style-combined.lite.tsx` added; existing `testdata/challenges/use-style.lite.tsx` unchanged; one unit test in each of the six target files (verified `cargo test -p mitosis-rs-core use_style` runs 11 matching tests, all pass).
- [x] Scope respected — `git diff --name-status main...feat/use-style-4mh7` touches only `crates/core/src/codegen/{alpine,liquid,lit,marko,mitosis,template}.rs` plus the new fixture; no `css.rs`, builder/ir/mod/qwik/angular/other targets/docs/.beans/scripts/goldens/components changes. `git diff main...feat/use-style-4mh7 -- testdata/goldens testdata/components` is empty.

## Findings

- none (no P1/P2/P3 findings in the lane). Note: docs are coordinator-owned post-merge and were intentionally not updated here; the bean already records RN/Swift as having no CSS model. A pre-existing Lit `--compat` quirk for components with dynamic `css` bindings (`ts_ok` falls back and omits semicolons in the class body) reproduces on `main` without this lane and is not introduced by the change.

## VERDICT: pass

All six target integrations emit valid useStyle stylesheets with passing unit tests, scope and goldens are clean, and the reviewer-run gate is green.
