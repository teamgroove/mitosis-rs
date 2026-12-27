# Lane default-props-60nf — top-level useDefaultProps (60nf)

## Why

Bean `mitosis-rs-60nf`: `collect_default_props` only reads an object literal inside the
component body; the documented Mitosis form calls `useDefaultProps({...})` at module
level, outside the component, and that call is silently dropped so defaults vanish.
Read the bean body with `beans show mitosis-rs-60nf`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/default-props-60nf" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/core/src/builder/mod.rs` — `collect_default_props` ~1664 and module/body
  statement loops in `build_with_file_mode`; `default_props` IR field.
- Targets consume `default_props` in `crates/core/src/codegen/*.rs` (likely no target
  edits needed).
- Fixtures/tests: `testdata/challenges/default-props-toplevel.lite.tsx`, unit tests in
  allowed files.

## Rules

1. **Allowed files.** Touch only `crates/core/src/builder/mod.rs` (only
   `collect_default_props` and its module-level scanning/merge helper + unit tests),
   `testdata/challenges/*.lite.tsx` (new fixture `default-props-toplevel.lite.tsx`; keep
   existing fixtures unchanged), and unit tests inside allowed files. If a target needs
   a fix to consume merged default props, report first or restrict to the specific
   `default_props` emission function and list it. Do not touch docs/content/JSX-LITE.md
   (coordinator updates after merge), docs/src/**, .beans/**, scripts/check.sh,
   testdata/golden/**, testdata/components/**, or other features' code paths.
2. **Acceptance.** Scan module-level statements for `useDefaultProps(...)` (including
   import from @builder.io/mitosis) and merge into the same IR `default_props` field as
   the body form, with body values winning on conflicts; both call sites produce
   identical default merging in all targets. Isolate all three call-site forms in tests:
   body-only, top-level-only, both-with-overlap. Fixture `default-props-toplevel`
   compiles and matches the original where supported. Existing goldens byte-identical;
   if a golden changes, stop and report instead of regenerating it.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). If shared CARGO_TARGET_DIR has stale paths from
   deleted worktrees, rerun with fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-60nf`.
   Paste step results in your report.
4. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention `mitosis-rs-60nf`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.
5. Docs row `useDefaultProps` moves partial -> supported; coordinator updates after
   merge; give recommended wording.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): module/body merge behavior, fixture/test results, limitations,
recommended docs wording, and check.sh numbers.
