# Review mitosis-rs-d4eh fragment-target-d4eh

- lane: feat/fragment-target-d4eh → not merged
- range: git diff main...feat/fragment-target-d4eh      (files touched: 5: crates/core/src/codegen/angular.rs, crates/core/src/codegen/vue.rs, testdata/challenges/fragment-keyed.lite.tsx, adapters/python/mitosis_rs/mitosis_rs_component.wasm, adapters/python/mitosis_rs/mitosis_rs_component.source; tip 8378c4d)
- reviewer: fresh general subagent, read-only (wrote only this file)
- date: 2026-12-27T04:20Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/fragment-target-d4eh` at HEAD 8378c4d; `CARGO_TARGET_DIR` unset; `git status --short` clean before and after.

| step | command | result |
|---|---|---|
| build | `cargo build --workspace --locked --bins` (step 0/6 of check.sh) | ok |
| test | `cargo test --workspace --quiet` (step 1/6) | 179 tests, 179 pass, 0 fail, 0 ignored |
| clippy | `./scripts/clippy.sh` (step 2/6) | ok, 0 warnings with -D warnings |
| goldens | `python3 scripts/compare.py` (step 3/6) | 36/36 identical (IR/react/svelte/vue/html/solid × button/counter/form/list/repro/slots), GREEN |
| wasm | `./scripts/check-python-component.sh` (step 4/6) | ok — matches current core (2813446 bytes, sha256 `467d718c935c889f4d67746021dc8cefc7ad176d40727f57f1fbe6a5601aef3e`); committed sidecar source fingerprint `f2a3a0b388a7b8e07977b69e9770d2e5e5d91e646b80d331bcbc58bf22f0496e` |
| local-paths | `python3 scripts/check-no-local-paths.py` (step 5/6) | ok, 60 published files |

`./scripts/check.sh` ended with `GREEN — mergeable.` `git diff main -- testdata/golden testdata/components` is empty (byte-identical to main). No files outside the 5 authorized files were touched by the commit; wasm/.source refresh was authorized for this lane, though main has since moved to 814fb0e ("bundled artifact is a release output - lanes never refresh it") and the merge aborts on the wasm binary conflict (coordinator resolves — see P3).

## Acceptance (from the bean)

- [ ] No target emits a literal `<Fragment>` — FAILED. Built CLI (`./target/debug/mitosis-rs -t <target> testdata/challenges/fragment-keyed.lite.tsx`) still emits literal `<Fragment>` tags for 7 targets: qwik (`<Fragment key=...>`), stencil (`<Fragment key=...>`), alpine (`<Fragment x-bind:key=...>`), liquid (`<Fragment>...`), marko (`<Fragment key=(...)>`), mitosis (`<Fragment key=...>`), template (`` `<Fragment key=...>` ``). Preact also prints `<Fragment>` (imported from preact, valid JSX fragment, but key dropped — see P2). qwik/stencil/alpine/liquid/marko/mitosis/template are outside the lane's allowed files, so this needs widened scope or follow-up beans before the bean's acceptance can hold.
- [ ] Keyed fragments keep their key where the target has a concept for it — PARTIAL. Angular fixture output uses `trackBy: trackByOption0` returning `` `key-${option}` ``; Vue standard places `:key="\`key-${option}\`"` on the rendered `<span>`; Vue compat test asserts `` <template :key="`key-${option}`" ...> `` and `:key="selected + option"` for state expression; Svelte keeps key in keyed each; Solid/Angular/Vue ok. However React emits `<>{...}` and Preact emits `<Fragment>` for the `.map` callback with no `key` at all (see P2).
- [x] Angular renders Fragment children in place (`<ng-container>` or bare children), no Fragment element — verifies on fixture (`<ng-container *ngFor=...><span>{{option}}</span></ng-container>`) and inline `<p><Fragment>...</Fragment></p>` unit test; Angular code paths `flat_node`/`render_node` unwrap Fragment children, `inline_piece_flat` declines to inline it.
- [x] Vue compat emits a valid key expression like standard — `modernize_key_expr` applied to compat template key; unit tests `fragment_keyed_fixture_has_no_fragment_tag` and `compat_fragment_key_uses_template_expression` pass; standard fixture output has no Fragment tag and key on child.
- [x] Fixture `fragment-keyed` added and asserts Angular/Vue output contain no Fragment tag — `testdata/challenges/fragment-keyed.lite.tsx`, with fixture tests in both `angular.rs` and `vue.rs` (Angular asserts no `<Fragment`, `<span>{{option}}</span>`, `return \`key-${option}\`;` for compat+modern; Vue asserts no `<Fragment` for compat+modern and compat template key).
- [~] `docs/content/JSX-LITE.md` Fragment row moves to supported — unchanged in this lane (coordinator-owned after merge per task note; wording still stale — see P3).
- [x] Gate green — all 6 steps green as measured above, including wasm step and 36/36 goldens.
- [x] Scope respected — only angular.rs, vue.rs, new fixture, plus authorized wasm/.source refresh; no docs/.beans/scripts/goldens/components edits; goldens byte-identical to main.

## Findings

- P1: Acceptance "No target emits a literal `<Fragment>`" is not met for the repo as a whole. Running the built CLI on `testdata/challenges/fragment-keyed.lite.tsx` shows unreplaced `<Fragment>` tags in qwik, stencil, alpine, liquid, marko, mitosis, and template. The lane correctly fixes Angular and Vue and does not touch these other targets (they are outside the allowed file set), but the bean's title/acceptance is cross-target and the worker explicitly listed them as still broken; either widen scope into those codegen files / follow-up beans or amend the bean acceptance before a pass.
- P2: Keyed Fragment loses key where target has key concept in React and Preact. Fixture output for react is `{props.items?.map((option) => (<> <span>{option}</span> </>))}` and preact is `{props.items?.map((option) => (<Fragment> <span>{option}</span> </Fragment>))}` — no `key` on the mapped Fragment/inner child (`with_loop_key` in react.rs explicitly refuses `Fragment`, and preact inherits the React generator output). Violates "keyed fragments keep their key where the target has concept for it"; needs a follow-up bean (files outside this lane).
- P3: `docs/content/JSX-LITE.md` line 550 Fragment row is untouched and now stale: still says status `partial`, "Angular emits a literal `<Fragment>` tag", and "Vue compat keeps the original key expression". Coordinator-owned per task note; update wording to supported/Angular in-place + Vue compat modernized key after merge.
- P3: Branch tip 8378c4d still carries refreshed `mitosis_rs_component.wasm` (2813446 bytes) and `.source` (`f2a3a0b...`), while main has moved to 814fb0e with a different wasm (2814273 bytes) and a newer fingerprint-only `scripts/check-python-component.sh` ("lanes never refresh"). Merge main aborted on the wasm binary conflict; coordinator must resolve the artifact/sidecar and re-run the merged gate. Also lit emits `<my-fragment>` wrapper rather than bare children (not literal `<Fragment>`, but not in-place translation either) — possible follow-up.

## VERDICT: fail

Angular/Vue fixes and the gate are green, but the bean's cross-target acceptance "No target emits a literal `<Fragment>`" still fails for qwik, stencil, alpine, liquid, marko, mitosis, and template (and React/Preact drop the key on keyed Fragments), so the lane cannot pass without widening or follow-up beans.
