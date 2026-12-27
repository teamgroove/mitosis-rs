# Review 7c6o create-context-7c6o

- lane: feat/create-context-7c6o → not merged
- range: git diff main...feat/create-context-7c6o      (files touched: 12)
- reviewer: fresh general subagent session, read-only except this file
- date: 2026-12-27T01:15Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 103 tests, 103 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

## Acceptance (from the bean)

- [x] A fixture project with a context file and one component consuming it builds for five targets — `context_module_and_consumer_build_for_five_targets` passes and emits files for react, solid, svelte, vue, html; however the Svelte/Vue context files and HTML consumer are not valid usable output (see findings).
- [ ] `docs/content/JSX-LITE.md` row `createContext` says *supported* — on this branch line 544 still reads `| createContext | missing | no builder handling... |`.
- [x] `scripts/check.sh` green — `./scripts/check.sh` printed `GREEN` with the gate numbers above.

## Findings

- P1: Context codegen emits invalid Svelte and Vue context modules. `svelte/src/theme.context.svelte` contains bare JavaScript (`const key = Symbol(); export default {...};`) with no `<script>` block, and `vue/src/theme.context.vue` likewise contains bare JavaScript with `export default` and no `<script>` block; neither file is a valid Svelte component/module or Vue SFC, yet consumers import them (`./theme.context.svelte`, `./theme.context.vue`). See `crates/core/src/codegen/svelte.rs:1044-1063` and `crates/core/src/codegen/vue.rs:1523-1534`, and fixture output.
- P2: The docs acceptance criterion is unmet: `docs/content/JSX-LITE.md:544` still marks `createContext` as `missing` with the pre-change explanation.
- P2: HTML output for the fixture is broken at runtime: `html/src/ThemeCard.html` emits `renderTextNode(el, theme.foo);` but the script never declares `theme` (it only declares `let context = null`). The test only asserts the substring `theme.foo`, so it does not catch the undefined identifier.
- P3: The new build test in `crates/build/tests/project_context.rs` only checks substrings and file existence, not syntax validity or imports, which is why the invalid Svelte/Vue modules and undefined HTML identifier pass. It also does not cover a context module that imports a value used in its object; `parse_context_module` discards imports, so such a reference would be emitted without its import.

## VERDICT: fail

The gate is green, but the lane misses the required docs update and emits invalid Svelte/Vue context modules plus a broken HTML consumer, so it is not mergeable as-is.
