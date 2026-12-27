# Lane style-backslash-zmj8 — useStyle backslash escaping tests (zmj8)

## Why

Bean `mitosis-rs-zmj8` (P3 from the 5b8d review): the new Qwik/Angular useStyle tests
cover backticks and `${` but not a literal backslash in `useStyle`; the shared
`escape_template_literal` backslash branch has no direct regression assertion in these
targets. Read the bean body with `beans show mitosis-rs-zmj8`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "escape_template_literal", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/style-backslash-zmj8" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `crates/core/src/codegen/qwik.rs` — useStyle/render_css tests near the bottom.
- `crates/core/src/codegen/angular.rs` — styles array/useStyle tests near the bottom.
- Shared helper `crates/core/src/codegen/css.rs::escape_template_literal`.

## Rules

1. **Allowed files.** Only touch `crates/core/src/codegen/qwik.rs` and
   `crates/core/src/codegen/angular.rs` — only unit tests in those files (add backslash
   escaping regression assertions; if they reveal a real escaping bug, fix the target's
   useStyle escape call in the same file and report it). Do not touch builder/ir,
   other targets, docs, `.beans`, scripts, goldens, components.
2. **Acceptance.** Add tests asserting a `useStyle` CSS string containing a literal
   backslash (alongside backtick/`${` if useful) emits valid escaped JS in Qwik
   `STYLES` template literal and Angular styles template literal; show the exact
   expected substring. Existing behavior must stay; tests pass.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report.
5. **Commit** in English with conventional prefix (`test(core):`) and mention
   `mitosis-rs-zmj8`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): tests added, escaping behavior verified, any bug found/fixed, and
check.sh numbers.
