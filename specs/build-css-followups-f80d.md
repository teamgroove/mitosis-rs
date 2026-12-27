# Lane build-css-followups-f80d — build CSS follow-ups (f80d, v5wk)

## Why

Two P3 follow-up beans from the project-css-fyzb review are still todo:
`mitosis-rs-f80d` (stylesheets imported only by non-Mitosis JS/TS files are not copied)
and `mitosis-rs-v5wk` (query/fragment stylesheet imports rejected despite extension
stripping). Read both bean bodies with `beans show <id>`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: tools hang off execute (`tools["lean-ctx"].ctx_*`); structural questions
  with `tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/build-css-followups-f80d" })`
  first; run `codegraph sync` after edits. If no ctx tools, stop and report.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/build/src/build.rs` — stylesheet copy helper/collection (~330-430), component
  branch (~649) vs non-Mitosis JS/TS branch (~650-684), dependency resolver
  (`resolve_relative_import_path` / `dependency_order`), `is_stylesheet_import` stripping.
- Tests: `crates/build/tests/project_css.rs`, `testdata/project-css/**`.

## Rules

1. **Allowed files.** Only touch `crates/build/src/build.rs` (stylesheet copy/resolution
   helpers; do not alter unrelated build/config behavior), `crates/build/tests/project_css.rs`
   (add tests), `testdata/project-css/**` (extend fixture only if needed; keep existing
   fixture behavior intact). Do **not** touch crates/core/**, docs/content/JSX-LITE.md or
   other docs (report if wording should change), `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`, adapters/python artifact (gate step 4
   NOTE expected on feature branch; never refresh/merge artifact).
2. **Acceptance.**
   - f80d: project build also copies relative stylesheet imports referenced by
     non-Mitosis JS/TS sources transpiled into target trees (e.g. `src/App.tsx` importing
     `./app.css` yields `dist/<target>/src/app.css`), deduplicated with component copies,
     missing files still rejected, absolute/package imports untouched; add a test that
     would have failed before (temp project or fixture).
   - v5wk: make query/fragment handling consistent: either resolve `./q.css?inline` /
     `./q.css#x` to the stripped local file for existence/copy while leaving emitted
     specifier unchanged, or stop stripping so behavior is not misleading; test the
     chosen behavior and ensure plain `./card.css` still copies exactly once.
   - Existing project-css tests and all goldens stay identical; gate all 6 steps green.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, Python wasm source NOTE on branch, no machine-local paths). If shared
   CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with fresh
   `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-f80d`. Paste step results.
4. **Commit** in English with conventional prefix (`fix(build):` / `test(build):`) and
   mention bean ids `mitosis-rs-f80d` and `mitosis-rs-v5wk`. Do not push. Run
   `git merge main` before reporting; if conflicts, stop and report instead of dropping
   either side.

## Report

Call horch done with one short paragraph, no backticks/$(): behavior changed for f80d and
v5wk, tests added, any limitation/docs note, and check.sh numbers.
