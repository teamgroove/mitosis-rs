# Lane vue-for-key-0r4n — Vue For key on rendered child (0r4n)

## Why

Bean `mitosis-rs-0r4n` (P3 from the gaps-a review): Vue codegen emits the loop key on
`<template :key="..." v-for="...">` instead of the rendered child element as Vue 3
expects. Read the bean body with `beans show mitosis-rs-0r4n`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "render_for", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/vue-for-key-0r4n" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/core/src/codegen/vue.rs` — only the For loop rendering and key helpers around
  the Vue `<template :key ... v-for>` emission (bean cites ~line 993; re-check after
  recent merges). Tests are at the bottom of `vue.rs`.

## Rules

1. **Allowed files (exact functions).** Only touch `crates/core/src/codegen/vue.rs` —
   the For-loop rendering / key emission function(s) and unit tests in that file. Do
   not touch style/css emission, refs, createContext, useTarget, hooks or Show paths.
   Do not touch any other file; if another fixture file is needed, stop and ask.
2. **Acceptance.** Vue 3 expects `:key` on the rendered child element rather than the
   `<template>` wrapper. Fix the key placement for the For keyed case (and Fragment key
   portability if it is in the same Vue key helper), with a unit test proving the key is
   on the child element. Existing `--compat` output and recorded goldens must stay
   byte-identical: if the fix would change a golden, restrict it to standard mode
   (`options.modern` / existing mode flag) or stop and report instead of regenerating.
   Verify keyed `testdata/challenges/for-key.lite.tsx` output for react/vue/svelte
   still works.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):`) and mention
   `mitosis-rs-0r4n`. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what changed in Vue key emission, standard vs compat behavior,
fixture/test evidence, and the check.sh numbers.
