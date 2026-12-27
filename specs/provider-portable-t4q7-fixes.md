# Lane provider-portable-t4q7 fixes — working Svelte/Vue/Mitosis Provider output (t4q7)

## Why

The fresh review of feat/provider-portable-t4q7 failed:
`reviews/t4q7-provider-portable-t4q7.md`. Gate is green and all 21 real targets have an
explicit outcome, but the fixture does not work in Svelte/Vue (missing prop declaration;
compat raw props.label) and Mitosis passthrough drops the consumer's useContext. Fix in
the same lane worktree/branch. Bean: `mitosis-rs-t4q7`.

## Read with lean-ctx — mandatory

Use ctx_read / ctx_multi_read for files, ctx_search for searches, ctx_shell for build/test summary, ctx_delta for large diffs, codegraph_explore first for structural questions, raw grep only if ctx cannot answer and bounded. In opencode tools hang off execute (tools["lean-ctx"].ctx_*). Run codegraph sync after edits. If no ctx tools, stop and report.

## Findings to fix

1. **P1 Svelte/Vue translated fixture missing prop declaration + compat raw props.label.**
   `apply_context_provider` in `crates/core/src/codegen/mod.rs` removes the Provider node
   and moves its `value={{ label: props.label }}` binding into `context.set` before
   generators run. `svelte.rs` `scan_props` (~1016-1021) and `vue.rs` `scan_refs`
   (~1757-1763) scan only `children`, so neither discovers `label`:
   modern Svelte emits `setContext(Context.key, { label: label })` with no
   `export let label;`; Vue emits `provide() { ... [Context.key]: { label: this.label }
   ... }` with no `props: ["label"]`. Fix prop discovery to include `context.set` values
   (or preserve provider binding scanning) in both generators. For `--compat`, the
   translated value currently keeps raw `props.label` inside Svelte/Vue scripts (invalid:
   no `props` identifier); normalize moved expression to `label`/`this.label` and declare
   the prop, or explicitly reject unsupported compat combination rather than emitting
   broken code. Add assertions for prop declarations, modern+compat, and SFC/JS validity.
2. **P2 Mitosis passthrough drops consumer useContext.**
   `-t mitosis context-provider-basic.lite.tsx` emits Context provider JSX and import but
   drops `const theme = useContext(Context)` and the `useContext` import, leaving
   `{theme.label}` undefined. Either carry `context.get`/`useContext` in `mitosis.rs` so
   the fixture works, or do not claim mitosis support (classify with clear error naming
   mitosis) and report; either way the fixture must compile/work for every target that
   claims support.
3. **P3 strengthen tests.** Add tests for outside-root provider, multiple/nested
   provider, missing `value` rejection across translated targets (vue/svelte/qwik), assert
   fixture consumer binding/import survives in each supporting target, pin exact
   TARGETS count == 21, and cover all three translated targets in nested test.

## Allowed files and rules

1. **Allowed files.** Provider/context handling only in `crates/core/src/codegen/mod.rs`,
   `crates/core/src/codegen/svelte.rs`, `vue.rs`, `mitosis.rs` (and other codegen target
   files only if a provider-specific bug requires it; report), fixture
   `testdata/challenges/context-provider-basic.lite.tsx`, unit tests inside allowed files.
   Do not touch builder/ir unless strictly needed (ask/report), docs/content/JSX-LITE.md
   (coordinator updates compatibility section after merge), .beans/**, scripts/check.sh,
   testdata/golden/**, testdata/components/**, adapters/python artifact (gate step 4
   prints expected NOTE on feature branch; never refresh/merge it).
2. **Gate:** `./scripts/check.sh` green all 6 steps (step 4 NOTE expected on branch). If
   shared CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with fresh
   `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-t4q7`. Paste results.
3. **Commit** English conventional prefix (`fix(core):`), mention `mitosis-rs-t4q7`, do
   not push. Run `git merge main` before reporting; if conflicts, stop and report instead
   of dropping either side.
4. Existing goldens byte-identical; if a golden changes, stop and report instead of
   regenerating it.

## Report

Call horch done with one short paragraph, no backticks/$(): Svelte/Vue modern+compat
output fix, Mitosis decision/output, tests added, final per-target category matrix, and
check.sh numbers.
