# Lane slot-text-r9az — plain-text Slot fallback string (r9az)

## Why

Bean `mitosis-rs-r9az`: `<Slot>` with an element fallback works, but a plain-text
fallback is emitted unquoted in React (`{props.children || Default child}`, invalid JS),
so a component with a text fallback does not compile in the most common target. Read the
bean body with `beans show mitosis-rs-r9az`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "render_slot Slot fallback React", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/slot-text-r9az" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/core/src/codegen/react.rs` — `render_slot` (~1444) and fallback rendering;
  also check other targets that concatenate a text fallback raw
  (`crates/core/src/codegen/*.rs` Slot handling).
- Fixtures/tests: `testdata/challenges/slot-fallback.lite.tsx`,
  `slot-named.lite.tsx` (must stay byte-identical), new fixture
  `testdata/challenges/slot-text-fallback.lite.tsx`; syntax/validity checks.

## Rules

1. **Allowed files.** Touch only `crates/core/src/codegen/react.rs` and other target
   files' Slot/text-fallback emission functions if they share the bug (name them in
   report; keep changes isolated to Slot fallback); new fixture
   `testdata/challenges/slot-text-fallback.lite.tsx`; unit tests inside allowed files.
   Do not touch builder/mod.rs, ir.rs, existing fixtures/goldens/components, docs
   (coordinator updates JSX-LITE row after merge), .beans/**, scripts/check.sh.
2. **Acceptance.** Plain-text `<Slot>` fallback emits a valid JS string literal in React
   (quoted/JSON-escaped as appropriate), and any other target emitting fallback text raw
   is fixed or reported. `<Slot>` with element fallback and named slots keep working;
   `slot-fallback` and `slot-named` outputs stay byte-identical. Fixture
   `slot-text-fallback` React output parses (use `node --check` on JSX-compatible check
   or repo `scripts/validity.sh` if applicable; report exact verification). Existing
   goldens byte-identical; if a golden changes, stop and report instead of regenerating
   it.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). If shared CARGO_TARGET_DIR has stale paths from
   deleted worktrees, rerun with fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-r9az`.
   Paste step results in your report.
4. **Commit** in English with conventional prefix (`fix(core):`) and mention
   `mitosis-rs-r9az`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.
5. Docs row `Slot` moves partial -> supported; coordinator updates after merge; give
   recommended wording.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): exact before/after React output, other targets touched, syntax
verification, limitations, recommended docs wording, and check.sh numbers.
