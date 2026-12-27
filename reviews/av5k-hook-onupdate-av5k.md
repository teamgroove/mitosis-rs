# Review av5k hook-onupdate-av5k

- lane: feat/hook-onupdate-av5k → not merged
- range: git diff main...feat/hook-onupdate-av5k (files touched: 8)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T04:20Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/hook-onupdate-av5k` as `./scripts/check.sh` (exit 0; `CARGO_TARGET_DIR` unset, so worktree-local `target/` was used; no shared-target path issue). Verified twice, second run via `bash -c` to confirm exit code 0. `git status --porcelain` was clean before and after.

| step | command | result |
|---|---|---|
| build | 0/6 `cargo build --workspace --locked --bins` | ok |
| test | 1/6 `cargo test --workspace --quiet` | 181 tests, 181 pass, 0 fail |
| clippy | 2/6 `./scripts/clippy.sh` | ok / 0 warnings |
| goldens | 3/6 `python3 scripts/compare.py` | 36/36 identical (6 targets × 6 cases) |
| wasm | 4/6 `./scripts/check-python-component.sh` | ok / 2815521 bytes, sha256 `22641bbf436471945df28b90c9501bc4501f3bce207bc7a7aed233fd394d8a41`; source fingerprint matches current core and bytes equal fresh build |
| local paths | 5/6 `python3 scripts/check-no-local-paths.py` | ok / 60 published files |

Final line: `GREEN — mergeable.`

## Acceptance (from the bean)

- [x] Fixture `testdata/challenges/hook-onupdate-all.lite.tsx` contains all three forms: absent deps, empty `[]`, and `[count]`; compiles and emits the effect in React, Vue, Solid and Svelte — verified with `./target/debug/mitosis-rs -t {react,vue,svelte,solid} testdata/challenges/hook-onupdate-all.lite.tsx`.
- [x] IR distinguishes absent vs empty vs non-empty — `--emit-ir` shows hook 0 keys `['code']` only (no `deps`/`depsArray`), hook 1 `deps: "[]"` / `depsArray: []`, hook 2 `deps: "[state.count]"` / `depsArray: ["state.count"]`; unit test `on_update_keeps_absent_and_empty_deps_distinct` locks this.
- [x] React: absent and empty emit `useEffect(() => { ... });` with no deps argument; non-empty emits `}, [count]);`; `onMount` still emits `}, []);`.
- [x] Vue Options API: absent and empty aggregate into one `updated() { ... }` (both `console.log` lines); non-empty keeps the existing `watch` / `onUpdateHook2` emission unchanged.
- [x] Solid: absent and empty emit plain `createEffect(onUpdateFn_0)` / `createEffect(onUpdateFn_1)`; non-empty keeps `createEffect(on(() => [onUpdateFn_2_count__()], onUpdateFn_2))`; `on` import is emitted only when a deps-based hook needs it.
- [x] Svelte: absent and empty emit `afterUpdate(() => { ... })` twice with `import { afterUpdate } from "svelte";`; non-empty keeps the reactive statement `$: onUpdateFn_2(...[count]);` (Svelte production generator already handled no/empty deps once the core no longer dropped them; lane adds the regression test).
- [x] Scope clean: 8 changed files are `crates/core/src/builder/mod.rs`, codegen `react.rs`/`vue.rs`/`solid.rs`/`svelte.rs` (tests only in svelte), fixture `hook-onupdate-all.lite.tsx`, and authorized bundled `adapters/python/mitosis_rs/mitosis_rs_component.{wasm,source}`. No docs, `.beans`, scripts, `check.sh`, goldens or components changes.
- [x] Goldens untouched and byte-identical: `git diff main...feat/hook-onupdate-av5k -- testdata/golden testdata/goldens testdata/components` empty; compare.py 36/36 identical.
- [x] Bundled wasm matches branch core: 2815521 bytes, sha256 `22641bbf436471945df28b90c9501bc4501f3bce207bc7a7aed233fd394d8a41`; sidecar source fingerprint `7ebdb61e75ac9a21b53e6d8ffcdf3e76182d668707030aad16a80b10c3e9de8f` verified by step 4/6 fresh build byte match.
- [x] Docs row `onUpdate` is coordinator-owned after merge (lane instructed not to fail for unchanged docs). **Wording note:** `docs/content/JSX-LITE.md:540` still says `partial` and “no dependency array or an empty `[]` is silently dropped”; coordinator must update that row to supported with both forms named when merging.

## Findings

No P1/P2/P3 findings.

## VERDICT: pass

All code acceptance criteria are verified in the diff and actual CLI output, scope is clean, goldens and components are unchanged byte-for-byte, and the full 6-step gate is green including the 181-test suite and wasm fingerprint match.
