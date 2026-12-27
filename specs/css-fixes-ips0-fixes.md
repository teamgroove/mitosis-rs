# Lane css-fixes-ips0 fixes — Angular inputs and Alpine/Liquid recursion (ips0, r4ua, pjt6, vc73)

## Why

The fresh review of feat/css-fixes-ips0 failed: `reviews/ips0-css-fixes-ips0.md`.
Gate is green and most css targets are fixed, but Angular emits an undeclared
`@Input() color` reference and Alpine/Liquid stop at a node with css and drop child
css. Fix them in the same lane worktree and branch. Beans: `mitosis-rs-ips0`,
`mitosis-rs-r4ua`, `mitosis-rs-pjt6`, `mitosis-rs-vc73`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "collect_props", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/css-fixes-ips0" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Findings to fix

1. **P1 Angular undeclared input for dynamic-style-only prop.**
   `crates/core/src/codegen/angular.rs`: `collect_props(component)` runs at ~line 1251
   before `collect_css_node` adds the dynamic `style` binding at ~line 1262, and
   `collect_props_from_node` skips the `css` binding. Output for
   `media-query-dynamic.lite.tsx` (modern and compat) uses
   `[ngStyle]="{ color: color }"` on div/span but only declares `@Input() cls;`;
   `color` is never declared. Fix ordering or include merged dynamic style prop refs
   when collecting inputs; add an assertion that Angular declares `@Input() color`.
2. **P2 Alpine/Liquid early return drops child css.**
   `crates/core/src/codegen/alpine.rs:159` and `crates/core/src/codegen/liquid.rs:116`:
   `collect_css_node` returns immediately after handling a node with a css binding, so
   descendants are never visited. For `media-query-dynamic.lite.tsx`, Alpine emits the
   root `x-bind:style` but the inner `<span css={{ color: props.color }}>` loses its
   dynamic style binding; Liquid likewise drops child css. Remove the early return and
   recurse into children.
3. **P3 strengthen fixture assertions.**
   The new fixture test in `crates/core/src/codegen/css.rs` only asserts absence of
   `color: props.color;` and `class=` count <= 1; it does not assert each target has an
   inline style binding/custom property or Angular declares the required `@Input`.
   Tighten assertions so P1/P2 would fail the test.

Docs row css is coordinator-owned after merge; report recommended wording (nested
dynamic declarations via class-scoped custom properties, `?? ""` class guard, inline
style bindings in non-React/Solid targets, Liquid omits dynamic style bindings, Swift
ignores CSS).

## Allowed files and rules

1. **Allowed files:** `crates/core/src/codegen/css.rs`,
   `crates/core/src/codegen/{alpine,angular,html,liquid,lit,marko,qwik,stencil,svelte,template,vue,webcomponent}.rs`
   (style-emission functions only; do not touch ref/forwardRef, createContext,
   useTarget, hooks, Show, For or metadata code), `testdata/challenges/*.lite.tsx`,
   unit tests inside allowed files. Do not touch builder/mod.rs, ir.rs,
   codegen/mod.rs, codegen/react.rs, codegen/solid.rs, docs, .beans, scripts, goldens,
   components.
2. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
3. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
4. **Commit** in English with conventional prefix (`fix(core):` / `test(core):`) and
   mention the bean ids. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report instead of dropping either side's work.
   After touching `crates/`, run `codegraph sync` in the worktree.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what changed for Angular/Alpine/Liquid and tests, any target limitation
left with reason, docs wording recommendation, and the check.sh numbers.
