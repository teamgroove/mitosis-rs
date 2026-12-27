# Review r9az slot-text-r9az

- lane: feat/slot-text-r9az → not merged
- range: git diff main...feat/slot-text-r9az      (files touched: 4)
- reviewer: fresh general subagent, read-only (only this file written)
- date: 2026-12-27T04:30Z

Files in range: `crates/core/src/codegen/react.rs`, `testdata/challenges/slot-text-fallback.lite.tsx`,
`adapters/python/mitosis_rs/mitosis_rs_component.source`, `adapters/python/mitosis_rs/mitosis_rs_component.wasm`.
Tip reviewed: `42e9dbb` on `feat/slot-text-r9az` (merge-base with main `cd7f6e6`; branch does not yet
contain main tip `c3b5e21`). Working tree clean before and after the gate.

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/slot-text-r9az` with a fresh
`CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-r9az` to avoid stale shared-target paths:

| step | command | result |
|---|---|---|
| 0/6 build | `cargo build --workspace --locked --bins` | ok |
| 1/6 test | `cargo test --workspace --quiet` | 176 passed, 0 failed, 0 ignored |
| 2/6 clippy | `./scripts/clippy.sh` | ok, 0 warnings with `-D warnings` |
| 3/6 goldens | `python3 scripts/compare.py` | 36/36 ok (6 components × IR + react/svelte/vue/html/solid), GREEN |
| 4/6 python component | `./scripts/check-python-component.sh` (lane's older script; no `--source-only`, so it built the release wasm) | ok, 2816315 bytes sha256 `20ad2feea829c4b063f5e65000313a883829a687d128d43103a5658c6d9f16e4`, byte-identical to bundled |
| 5/6 local paths | `python3 scripts/check-no-local-paths.py` | ok, no machine-local absolute paths in 60 published files |

Overall `./scripts/check.sh`: exit 0, `GREEN — mergeable.` Note: the branch still carries the
pre-`--source-only` script; main's newer script records the fingerprint and allows stale fingerprints
on feature branches. Ran here was the branch's older script, which rebuilt the wasm (34s) and passed.

## Acceptance (from the bean and lane spec)

- [x] Plain-text `<Slot>` fallback emits a valid JS string literal in React — `render_slot_fallback` in `crates/core/src/codegen/react.rs` uses `serde_json::to_string(text.trim())` for static `_text` and keeps `convert_quotes` for dynamic `_text` bindings. Fixture React output is `<>{props.title || "Default title"}</>` and `<>{props.children || "Default body"}</>`. Unit test `slot_text_fallback_is_quoted_string_literal` covers named text, embedded apostrophe/quote (`"It's \"fine\""`), and element fallback `<p>Default body</p>`.
- [x] Fixture React output parses — `mitosis-rs-validate --target react testdata/challenges/slot-text-fallback.lite.tsx` -> `1 components × 1 targets checked (1 cases, 0 errors)`; full check over the fixture -> `1 components × 15 targets checked (16 cases, 0 errors; not checked, own syntax: marko)`. Vue and Svelte outputs pass `scripts/parse-check.mjs` (exit 0). Raw `node --check` on the React file fails only because Node does not parse JSX (`Unexpected token '<'`), so the repo's oxc-based validity checker was used, as the spec permits.
- [x] Element fallback and named slots keep working — output shows named slot `props.title || "Default title"`, default slot `props.children || "Default body"`; unit test asserts element fallback is still `<p>Default body</p>` unchanged.
- [x] `slot-fallback` and `slot-named` outputs byte-identical — compiled both fixtures with the lane binary and main's existing binary across all 21 targets; `cmp` found zero differences.
- [x] Any other target concatenating text fallback raw is fixed or reported — compiled `slot-text-fallback` for all 21 targets; only the React-family targets (`react`, `preact`, `rsc`, `taro`) share `render_slot` and are fixed. `reactNative` already wraps fallback text in `<Text>`; Vue/Svelte/Angular/Lit/Alpine/Liquid/Marko/Qwik/Stencil/Swift/template emit native/target slot syntax (no raw concatenation); webcomponent/customElement emit HTML text fallback; Solid emits existing `<Slot>` markup. No other raw concatenation found.
- [x] Existing goldens byte-identical — `git diff main...feat/slot-text-r9az -- testdata/golden testdata/components` is empty; compare.py GREEN.
- [x] Scope respected — only `crates/core/src/codegen/react.rs`, new fixture `testdata/challenges/slot-text-fallback.lite.tsx`, and refreshed Python wasm/source for the gate (plus lane spec/bean files already on branch before the fix commit). No builder/ir/docs/scripts/goldens/component edits. The wasm/source files are allowed only for gate refresh; they must not be merged — coordinator takes main's side.
- [x] Docs row `Slot` — unchanged on branch as coordinator-owned after merge; current main row still reads `partial` with the plain-text-invalid-JS warning. Recommended wording: `| Slot | supported | <Slot name>, default slot, plain-text and element fallbacks; named slots project as props.<name> |`. Do not fail on this per task instructions.
- [x] Gate green — see table above, exit 0.

## Findings

- P1: none.
- P2: none.
- P3 (merge hygiene, expected): branch is based on `cd7f6e6`, not main `c3b5e21`; it carries the older `scripts/check.sh` / `scripts/check-python-component.sh` and refreshed `adapters/python/mitosis_rs/mitosis_rs_component.{wasm,source}`. Gate here passed under that older script only because the artifact was refreshed; on merge the coordinator must keep main's script and take main's side for the bundled Python artifact files (artifact is a release output, lanes never merge it).
- P3 (coordinator-owned, expected): `docs/content/JSX-LITE.md` Slot row still says `partial` and warns of unquoted plain-text fallback; update after merge with wording above.

## VERDICT: pass

React plain-text Slot fallback is now a properly quoted/escaped JS string literal, element/named slots and goldens are unchanged, all targets were checked, and the reviewer-run 6-step gate is green with 176 tests passing.
