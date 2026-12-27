# Lane fragment-target-d4eh — Fragment translated per target (d4eh)

## Why

Bean `mitosis-rs-d4eh`: `<Fragment>` lands in IR and React/Svelte/Solid handle it, but
Angular emits a literal `<Fragment>` tag (not an Angular construct) and Vue compat mode
keeps the original key expression, so keyed fragments are not portable. Read the bean
body with `beans show mitosis-rs-d4eh`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "Fragment rendering Angular Vue key", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/fragment-target-d4eh" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/core/src/codegen/angular.rs` — Fragment rendering in node emission (~fragment
  handling around node renderer; Angular emits literal `<Fragment>` today).
- `crates/core/src/codegen/vue.rs` — Fragment/key handling in standard and compat
  renderers (~627, ~901, ~1070, tests ~2125).
- Fixtures/tests: `testdata/challenges/fragment-keyed.lite.tsx`; existing fragment
  fixtures/challenges and goldens must stay unchanged.

## Rules

1. **Allowed files.** Touch only `crates/core/src/codegen/angular.rs` (Fragment
   rendering function/tests) and `crates/core/src/codegen/vue.rs` (Fragment/key
   emission functions/tests), plus new fixture `testdata/challenges/fragment-keyed.lite.tsx`
   and unit tests inside those files. Do not touch other targets, builder/ir, existing
   goldens/components, docs/content/JSX-LITE.md (coordinator updates row after merge),
   .beans/**, scripts/check.sh.
2. **Acceptance.** Angular renders the fragment's children in place (`<ng-container>` or
   bare children) instead of a `Fragment` element; Vue compat emits a valid key
   expression like standard mode while preserving any valid existing key behavior; no
   target emits a literal `<Fragment>` tag (check Angular, Vue, React, Svelte, Solid and
   any target in the codegen matrix), keyed fragments keep their key where the target
   has a concept for it. Fixture `fragment-keyed` asserts Angular and Vue outputs
   contain no `Fragment` tag. Existing goldens byte-identical; if a golden changes, stop
   and report instead of regenerating it.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). If shared CARGO_TARGET_DIR has stale paths from
   deleted worktrees, rerun with fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-d4eh`.
   Paste step results in your report.
4. **Commit** in English with conventional prefix (`fix(core):`) and mention
   `mitosis-rs-d4eh`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.
5. Docs row `Fragment` moves partial -> supported; coordinator updates after merge; give
   recommended wording and exact target coverage.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): Angular/Vue behavior before/after, per-target Fragment coverage/key
concept, fixture assertions, limitations, recommended docs wording, and check.sh numbers.
