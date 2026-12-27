# Review t4q7 provider-portable-t4q7

- lane: `feat/provider-portable-t4q7` (tip `9c8c1fc`) → not merged
- range: `git diff main...feat/provider-portable-t4q7` (files touched: 6)
- reviewer: fresh general subagent, fresh context, read-only except this artifact
- date: 2026-12-27T05:40Z

## Gate, run by the reviewer itself

Ran `./scripts/check.sh` in `/home/agents/workspace/projects/mitosis-rs-wt/provider-portable-t4q7` with fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-t4q7`. Exit code 0 (`GREEN — mergeable`). The worktree `target/debug/mitosis-rs` binary used by `scripts/compare.py` has the same sha256 (`fc7371128dc72f64108d3726b12914f908dd00255a84cd09bb73dd7a69869694`) as the fresh binary. `git status --porcelain` was clean before and after the gate.

| step | command | result |
|---|---|---|
| 0/6 build | `cargo build --workspace --locked --bins` | ok (finished in 3.46s with fresh target dir) |
| 1/6 test | `cargo test --workspace --quiet` | 227 tests, 227 pass, 0 fail |
| 2/6 clippy | `./scripts/clippy.sh` | ok, 0 warnings with `-D warnings` |
| 3/6 goldens | `python3 scripts/compare.py` | 36/36 identical (6 components × IR + 5 targets), GREEN |
| 4/6 python artifact | `./scripts/check-python-component.sh --source-only` | ok, expected NOTE (bundled component older than branch core; not refreshed) |
| 5/6 local paths | `python3 scripts/check-no-local-paths.py` | ok, no machine-local paths in 60 published files |

The provider tests (`context_provider_basic_is_carried_or_rejected_by_every_target`, `mitosis_keeps_its_compat_output_for_a_plain_context_consumer`, `translated_context_provider_declares_props_in_both_modes`, `context_provider_misuse_is_rejected_with_the_target_named`) are present and passed in the gate.

## Acceptance (from the bean)

- [x] Every target in `codegen::TARGETS` has an explicit outcome, never silence — 21/21 verified by running the fresh `mitosis-rs` CLI on `testdata/challenges/context-provider-basic.lite.tsx` for every target in both modern and compat modes:
  - **Passthrough (7):** `react`, `reactNative`, `preact`, `rsc`, `taro`, `solid`, `mitosis` — all exit 0, keep `<Context.Provider>`, keep `const theme = useContext(Context)` and `theme.label` (modern + compat). Mitosis output re-parses via `--emit-ir -` in both modes (rc 0, valid IR with `context.get.theme`).
  - **Translated (3):** `svelte` exits 0 and emits `setContext(Context.key, { label: label })` + `let theme = getContext(Context.key);` with no `<Context.Provider`, valid `<script>` SFC, `export let label;` in modern + compat, and no raw `props.label`; `vue` exits 0 with `<template>`/`defineComponent`, `props: ["label"]`, `provide()` returning `[Context.key]: { label: this.label }`, `inject: { theme: Context.key }`, no raw `props.label`, no diagnostics in modern; `qwik` exits 0 with `useContextProvider(Context, useStore({ label: props.label }))` and `const theme = useContext(Context);`, no `<Context.Provider>`. Vue compat retains the pre-existing `Could not replace node.` golden diagnostic lines (same as other compat Vue fixtures), and compat omits the `defineComponent` import exactly as existing compat goldens do; the SFC body and props are valid.
  - **Clear error (11):** `html`, `angular`, `stencil`, `lit`, `alpine`, `liquid`, `marko`, `template`, `swift`, `webcomponent`, `customElement` — all exit 1 in both modes with `context provider <Context.Provider> is not portable to <target>; <reason>` naming the target, empty stdout.
- [x] Fixture `context-provider-basic` with provider + consumer works for every target claiming support and fails loudly naming the target for every target that does not — all 21 actual CLI outputs above inspected; prior P1/P2 defects are fixed.
- [x] Root/multiple/missing-value handling — unit test `context_provider_misuse_is_rejected_with_the_target_named` asserts provider outside root/nested under `<section>`, sibling providers, two providers, and missing `value` are rejected with the target named plus `root` / `more than once` / `no value attribute` for `svelte`, `vue`, and `qwik`, while `react` keeps the JSX untouched for all four forms.
- [x] Unit tests/fixture present and passing — `testdata/challenges/context-provider-basic.lite.tsx` added; matrix test pins `TARGETS.len() == 21`, asserts passthrough provider + consumer line + `theme.label` per passthrough target (including re-parsing Mitosis output), translated construct + exact consumer line per translated target, and error containing target name for unsupported targets; modern + compat prop declaration/no-raw-props tests for Svelte and Vue; Mitosis consumer carried in both modes for provider components and compat byte parity for plain context consumers.
- [x] Scope and artifacts clean — diff is exactly 6 files: `crates/core/src/codegen/mod.rs`, `crates/core/src/codegen/qwik.rs`, `crates/core/src/codegen/mitosis.rs`, `crates/core/src/codegen/svelte.rs`, `crates/core/src/codegen/vue.rs`, `testdata/challenges/context-provider-basic.lite.tsx`. No builder/ir/docs/.beans/scripts/check.sh/adapters/goldens/components edits; no secrets. `git diff main...feat/provider-portable-t4q7 -- testdata/golden testdata/components` is empty; goldens byte-untouched. No untracked artifacts; worktree status clean before and after review.
- [x] Existing ctx fixtures parity / goldens unchanged — comparing main and branch CLIs on `context-basic`, `ctx-multi-fields`, `ctx-show`, `ctx-theme` across all 21 targets in modern + compat: zero differences except intentional modern-mode Mitosis output now carries the previously dropped consumer binding/import; compat output is byte-identical for all four fixtures, and all other targets/modes are identical. Gate comparison is 36/36 identical.
- [x] Gate green 6/6 — see gate table above.
- [x] 21 vs 22 reconciliation — `codegen::TARGETS` has **21** entries (`--list` shows 21), pinned by test; `codegen/` has 22 `.rs` files because `mod.rs` plus non-target helper `css.rs` are included and `webcomponent.rs` serves both `webcomponent` and `customElement`. The bean's "twenty-two codegens" phrase is an off-by-one miscount; no 22nd target exists.
- [x] Docs (`docs/content/JSX-LITE.md`) — coordinator-owned after merge, unchanged in this lane as instructed. Wording note: current compatibility section still says `<Context.Provider>` is carried only by React, React Native, Qwik, Solid and Swift and emitted as a meaningless tag elsewhere. After merge update it to name passthrough `react`, `reactNative`, `preact`, `rsc`, `taro`, `solid`, `mitosis`; translated `svelte` (`setContext`/`getContext`), `vue` (`provide`/`inject`), `qwik` (`useContextProvider`/`useStore`); clear error `html`, `angular`, `stencil`, `lit`, `alpine`, `liquid`, `marko`, `template`, `swift`, `webcomponent`, `customElement` (Swift is now an explicit error, Qwik is translated rather than passthrough).

## Findings

No blocking findings. Prior fail findings re-verified as resolved:

- P1 resolved: Svelte (`scan_props_value`) and Vue (`scan_context_set_refs`) now scan `context.set`, so both modern and compat declare `label` and emit `label: label` / `label: this.label` with no raw `props.label`; tests assert declarations and SFC shape in both modes.
- P2 resolved: Mitosis carries `const theme = useContext(Context)` and imports `useContext` for the provider fixture in modern and compat; emitted source re-parses in both modes. Standard mode also fixes plain context consumers; compat keeps byte parity for non-provider fixtures.
- P2 resolved: Compat Svelte/Vue no longer emit raw `props.label`; provider-moved Vue entries are normalized to `this.label` while hand-written `setContext` entries keep existing output.
- P3 resolved: `TARGETS` is pinned to 21; the matrix asserts consumer lines per target; outside-root/sibling/two-provider/missing-value rejection is tested for svelte/vue/qwik while react keeps JSX.
- P3 note (non-blocking, coordinator-owned): docs compatibility section wording is stale by design for this lane; update it after merge as noted above.

## VERDICT: pass

Gate is green 6/6 with goldens untouched, all 21 targets have explicit verified outcomes, and the provider fixture now produces valid output or a target-named error on every target in both modern and compat modes with the prior P1/P2/P3 gaps closed.
