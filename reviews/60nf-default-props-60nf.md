# Review 60nf default-props-60nf

- lane: feat/default-props-60nf → not merged (tip 999f682)
- range: git diff main...feat/default-props-60nf (files touched: 4)
- reviewer: fresh general subagent, fresh context, read-only except this file
- date: 2026-12-27T04:10Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/default-props-60nf` with `./scripts/check.sh` (6 steps; `CARGO_TARGET_DIR` unset, no rerun needed). `git status --porcelain` was empty before and after.

| step | command | result |
|---|---|---|
| 0 build | cargo build --workspace --locked --bins | ok |
| 1 test | cargo test --workspace | 181 tests, 181 passed, 0 failed |
| 2 clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| 3 goldens | python3 scripts/compare.py | 36/36 identical (IR 6 + react/svelte/vue/html/solid 30) |
| 4 wasm | ./scripts/check-python-component.sh | ok: `adapters/python/mitosis_rs/mitosis_rs_component.wasm` matches current core (2814273 bytes, sha256 `72959a52c0e9aae4a78c0c795914d4760477d2d4d943b63c2e94e7597d9aa599`) |
| 5 local paths | python3 scripts/check-no-local-paths.py | ok: no machine-local absolute paths in 60 published files |

`./scripts/check.sh` ended `GREEN — mergeable.`

## Scope / diff check (999f682)

`git diff --name-status main...feat/default-props-60nf` touches exactly:
- `M crates/core/src/builder/mod.rs` (+53: module-level `collect_default_props(stmt)?` scan in `build_with_file_mode`, three unit tests `default_props_body_only`, `default_props_toplevel_only`, `default_props_toplevel_and_body_merge_with_body_winning`)
- `A testdata/challenges/default-props-toplevel.lite.tsx`
- `M adapters/python/mitosis_rs/mitosis_rs_component.wasm` (2815778 → 2814273 bytes)
- `M adapters/python/mitosis_rs/mitosis_rs_component.source` (`41d2e911...` → `c174c4fa...`)

No docs, beans, scripts, goldens, components or other source files changed. `git diff main...feat/default-props-60nf -- testdata/golden testdata/components docs` is empty; `git status` is clean.

Implementation check: `for stmt in &program.body` now calls `ctx.collect_default_props(stmt)?` before the component-body statement loop; `collect_default_props` inserts into `self.default_props` (`Map::insert`), so module-level entries are collected first and body entries overwrite on conflict (body wins). Only direct `Identifier` callee `useDefaultProps` with an object literal is accepted; non-object argument rejects; `@builder.io/mitosis` import remains dropped via `collect_imports` (asserted in `default_props_toplevel_only`). No secrets or stray artifacts in diff.

Challenge checks run by reviewer:
- `python3 scripts/challenges.py default-props-toplevel --strict` → `21/21 cases green (1 components × 21 targets)`
- `python3 scripts/challenges.py props-defaults --strict` → `21/21 cases green (1 components × 21 targets)` (existing body-form fixture, proving both call sites match the original across all 21 targets)

## Acceptance (from the bean)

- [x] top-level `useDefaultProps(...)` parsed: module-level statements scanned in `build_with_file_mode`, merged into same IR `defaultProps` field as body form, body wins on conflict; unit tests cover body-only, top-level-only, both merge; fixture `default-props-toplevel` added — evidence: `crates/core/src/builder/mod.rs:84,1665-1710,3108-3158`, gate tests 181/181 pass.
- [x] Both call sites produce identical default merging in all targets — evidence: `challenges.py default-props-toplevel --strict` 21/21 and `challenges.py props-defaults --strict` 21/21 green vs original.
- [x] `@builder.io/mitosis` import dropped as before — evidence: `default_props_toplevel_only` asserts `imports` empty; gate passes.
- [x] Only direct identifier + object literal supported — evidence: `collect_default_props` matches `Statement::ExpressionStatement` → `CallExpression` → `Identifier("useDefaultProps")` with `ObjectExpression` first arg only.
- [x] docs/content/JSX-LITE.md `useDefaultProps` row: coordinator-owned after merge; docs intentionally unchanged in this lane. Note wording: current row (line 541) still says `partial` and "top-level `useDefaultProps(...)` outside the body is silently dropped (only function-body statements scanned)" and cites stale line range `builder/mod.rs:527-572`; lines 165 and 578 also describe top-level useDefaultProps as unsupported/should be converted. Coordinator must update that row (likely to supported) and related wording in the post-merge docs commit. Not treated as a lane finding.
- [x] Gate green; recorded goldens byte-identical — evidence: `check.sh` 6/6 steps green; `compare.py` 36/36 identical; goldens/components untouched vs main.
- [x] Lane claims verified — wasm refreshed to 2814273 bytes, sha256 `72959a52…a599`, source fingerprint updated and step 4/6 passes; scope exactly the allowed 4 files.

## Findings

- None (no P1/P2/P3 blocking findings). Docs wording above is noted as coordinator-owned per the lane spec.

## VERDICT: pass

Top-level `useDefaultProps` parsing with body-wins merge is implemented in scope, both body and top-level fixtures match the original on 21/21 targets, and the full 6-step gate (including the Python wasm fingerprint) is green with goldens byte-identical.
