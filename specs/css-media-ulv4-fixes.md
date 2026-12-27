# Lane css-media-ulv4 fixes — media-query hoisting edge cases (ulv4)

## Why

The review of feat/css-media-ulv4 passed the main media-query behavior but found two
P2 correctness bugs in the React/Solid hoisting path plus a P3 documentation point.
Fix them in the same lane worktree and branch. Bean: `mitosis-rs-ulv4` (read with
`/home/agents/.local/bin/beans show mitosis-rs-ulv4`).

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "hoist_walk", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/css-media-ulv4" })`
first, then ctx_search.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Findings to fix

1. **P2 duplicate class attribute when hoisting media css**
   `crates/core/src/codegen/css.rs:357-369` (`hoist_walk`): it inserts
   `properties.class` without considering an existing dynamic `bindings.class`. With
   `class={props.cls}` plus a media query, React emits
   `<div className="mitosis-x-1" className={props.cls}>` and Solid emits duplicate
   `class` attributes — invalid JSX/TS, and the generated media class is
   overridden/lost. Merge the generated class with an existing dynamic class binding
   into one valid attribute (e.g. a template/expression combining both) for React and
   Solid; keep static class merging working too.
2. **P2 dynamic css value + media query emits invalid CSS**
   `crates/core/src/codegen/css.rs:353-374`: hoisting parses the whole `css` object as
   static CSS. If a media query is present alongside a dynamic value
   (`css={{ color: props.color, '@media ...': {...} }}`), React/Solid emit literal
   `color: props.color;` in CSS (invalid; style lost), whereas flat dynamic CSS
   previously stayed as a JS style expression. Preserve dynamic values: emit only
   static declarations into the stylesheet/media block (or keep the dynamic part as a
   valid JS style expression) and never turn an expression into literal CSS text. Add
   tests for flat dynamic css, and for media + dynamic css.
3. **P3 docs wording (coordinator updates docs after merge)**
   The docs row `css` must name React Native (cannot express media queries; strips
   nested media blocks while keeping flat styles) and ideally Swift (emits no CSS at
   all, pre-existing). Report the exact target coverage so the coordinator can word it.

## Allowed files and rules

1. **Allowed files:** `crates/core/src/codegen/*.rs` (style emission / media hoisting
   only; do not touch hooks, `Show`, `For`, context, refs or `useTarget`),
   `testdata/challenges/media-query.lite.tsx` or another new
   `testdata/challenges/*.lite.tsx` fixture, and unit tests inside the allowed files.
   Do not touch `builder/mod.rs`, `ir.rs`, `docs/content/JSX-LITE.md`, `.beans/**`,
   `docs/src/**`, `scripts/check.sh`, `testdata/golden/**`, `testdata/components/**`.
2. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
3. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
4. **Commit** in English with conventional prefix (`feat(core):` / `fix(core):`) and
   mention `mitosis-rs-ulv4`. Do not push. Before reporting, run `git merge main` inside
   your branch; if it conflicts, stop and report instead of dropping either side.
5. After merging report, run `codegraph sync` if crates/ changed.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what you fixed, the exact React/Solid output for the dynamic class and
dynamic css cases, the docs wording you recommend, and the check.sh numbers.
