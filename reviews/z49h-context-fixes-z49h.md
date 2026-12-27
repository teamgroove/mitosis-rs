# Review z49h context-fixes-z49h

- lane: feat/context-fixes-z49h → not merged
- range: git diff main...feat/context-fixes-z49h      (files touched: 3)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T02:30Z

## Gate, run by the reviewer itself

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 148 tests, 148 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical |

`./scripts/check.sh` printed `GREEN`; `git status --short` in the lane worktree was clean before and after. The range touches only `crates/core/src/builder/mod.rs`, `crates/core/src/codegen/mod.rs`, and `crates/core/src/codegen/svelte.rs`; no golden, component, testdata, ir.rs, project.rs, docs, bean, or script files are modified in the lane diff. (`testdata/challenges/use-style.lite.tsx` differs only because current `main` contains the later use-style merge, which is not in this lane's base; the lane itself did not touch it.)

## Acceptance (from the bean)

- [x] z49h: make `createContext` `reactive` handling consistent across targets or reject/document clearly, with tests — `parse_context_module` now rejects `{ reactive: true }` with a clear `file: context: createContext option reactive: true is not supported: ...` error for every target; `reactive: false` is accepted and emits no `type` field; `render_context_object` defensively rejects reactive context IR for react/solid/svelte/vue; the Svelte-only `writable` special case is removed. New tests `context_reactive_option_is_rejected_consistently`, `context_reactive_false_is_accepted_without_reactive_type`, and `reactive_context_ir_is_rejected_for_all_script_targets` pass. The existing `testdata/project-context` fixture does not use `reactive` and still builds for all five targets (`context_module_and_consumer_build_for_five_targets` passes). Coordinator docs wording recommendation post-merge: state that `createContext(..., { reactive: true })` is explicitly unsupported/rejected consistently rather than silently ignored on some targets.
- [x] cc73: preserve or explicitly reject top-level declarations/imports and computed keys, never silently flatten, with tests — `parse_context_module` rejects top-level declarations and any non-import/default-createContext statements with a clear `top-level declarations in createContext module are not supported` error, rejects foreign imports with the offending module path, and rejects computed keys in both the context object and options (`computed keys ... are not supported`). New tests `context_top_level_declarations_are_rejected_clearly`, `context_foreign_imports_are_rejected_clearly`, and `context_computed_keys_are_rejected_clearly` pass. Numeric/bigint literal keys remain static literal keys, not computed.
- [x] Scope and gate: only the allowed context parse/emission helpers were changed; goldens and `testdata/golden` / `testdata/components` are unchanged; `./scripts/check.sh` is green with the measured numbers above.

## Findings

No P1/P2/P3 code findings. The only follow-up is the coordinator-owned post-merge docs wording noted under z49h.

## VERDICT: pass

Both findings are fixed with clear consistent rejection and passing tests, the five-target context fixture still builds, goldens are byte-identical, and the reviewer-run gate is green.
