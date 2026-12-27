# Lane use-ref-forward-sf31 fixes — valid Solid fixture output (sf31)

## Why

The fresh review of feat/use-ref-forward-sf31 failed:
`reviews/sf31-use-ref-forward-sf31.md`. Gate is green, but the new
`testdata/challenges/use-ref.lite.tsx` emits invalid Solid syntax
(`onInput={(event) => (label() = event.target.value)}`, reported by
`./scripts/validity.sh` as `Cannot assign to this expression`), so the acceptance
criterion "fixture binding a ref to an input and reading .current/.value compiles per
target" is not met. Fix in the same lane worktree and branch. Bean:
`mitosis-rs-sf31`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "onInput", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-ref-forward-sf31" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Findings to fix

1. **P2 invalid Solid output for use-ref fixture.**
   `testdata/challenges/use-ref.lite.tsx` has `onChange={(event) => (state.label = event.target.value)}`
   which Solid codegen transforms into invalid `onInput={(event) => (label() = event.target.value)}`
   (`Cannot assign to this expression` in `./scripts/validity.sh`). Fix this: either
   fix the Solid inline state-assignment transform in `crates/core/src/codegen/solid.rs`
   (within allowed files) or rewrite the fixture handler to a portable form (e.g. a
   state method / setter call) so `use-ref.lite.tsx` compiles validly for all targets
   including Solid. Verify with `./scripts/validity.sh` that the fixture no longer adds
   a validity error and keep the ref binding/reading `.current`/`.value` coverage.
2. **P3 lit compat dangling ref.** `crates/core/src/codegen/lit.rs:16-33` strips
   `.current` to bare `inputRef` in all modes, but legacy/`--compat` Lit does not emit a
   `@query` field, leaving `inputRef` undeclared in compat output. Restrict the rewrite
   to modern or emit the query field in compat too. If not fixed in this lane, it will be
   tracked by a follow-up bean; report which.
3. **P3 unsupported targets left with dangling refs** (html, angular, qwik, stencil,
   marko, swift, webcomponent, template, liquid — unchanged from main, now exercised by
   fixture): add a doc/report note and follow-up bean; do not overstate coverage.
4. **P3 parser edges**: `export const Foo = forwardRef(...)` is not found; anonymous
   `export default forwardRef((props, ref) => ...)` gets component name `Context` via
   CLI fallback. Fix if cheap or leave to follow-up bean; report.

Docs rows `useRef` and `forwardRef` are coordinator-owned after merge; give exact
supported/limitation wording in your report.

## Allowed files and rules

1. **Allowed files:** `crates/core/src/ir.rs`, `crates/core/src/builder/mod.rs` (useRef /
   forwardRef only), `crates/core/src/codegen/*.rs` (ref/forwardRef emission and Solid
   assignment fix only; do not touch css media/style code or useTarget scanner),
   `testdata/challenges/*.lite.tsx` (use-ref/forward-ref fixtures), unit tests inside
   allowed files. Do not touch docs/content/JSX-LITE.md, .beans/**, docs/src/**,
   scripts/check.sh, testdata/golden/**, testdata/components/**.
2. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths); also run `./scripts/validity.sh` and report that
   the new fixture adds no validity error. Note `validity.sh` has one pre-existing
   error for media-query-dynamic.lite.tsx; do not fix unrelated pre-existing errors.
3. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
4. **Commit** in English with conventional prefix (`fix(core):` / `test(core):`) and
   mention `mitosis-rs-sf31`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report instead of dropping either side's work.
   After touching `crates/`, run `codegraph sync` in the worktree.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what you fixed (Solid validity result), lit compat decision, which
P3s remain (with bean ids if left), exact docs wording recommendation, and gate numbers.
