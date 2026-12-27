# Lane use-style-4mh7 — useStyle coverage on unnamed targets (4mh7)

## Why

Bean `mitosis-rs-4mh7` (P3 from the useStyle review): Lit, Alpine, Liquid, Marko,
template and the mitosis passthrough silently drop `useStyle`; React Native and Swift
have no CSS stylesheet model. Read the bean body with `beans show mitosis-rs-4mh7`.
Either wire `useStyle` for targets where it is straightforward/valid or verify and
report exact behavior/limits so the docs row is accurate.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "useStyle", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-style-4mh7" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `crates/core/src/codegen/css.rs` — `component_style` (~355) and
  `merge_component_style` (~390) helpers.
- Target generators: `crates/core/src/codegen/{lit,alpine,liquid,marko,template,mitosis}.rs`
  (useStyle/style emission functions). Also inspect `react_native.rs`/`swift.rs` output
  only to report their no-CSS-model behavior (do not edit them here).
- Fixture/tests: `testdata/challenges/use-style.lite.tsx`, unit tests inside allowed
  files.

## Rules

1. **Allowed files (exact functions).** Only touch:
   - `crates/core/src/codegen/{lit,alpine,liquid,marko,template,mitosis}.rs` — only
     useStyle/style emission functions for these targets.
   - `crates/core/src/codegen/css.rs` — only `component_style` /
     `merge_component_style` or new useStyle helpers if genuinely needed.
   - `testdata/challenges/*.lite.tsx` — new fixture(s) only; existing
     `use-style.lite.tsx` input stays unchanged.
   - unit tests inside allowed files.
   Do **not** touch `builder/mod.rs`, `ir.rs` (other lanes: sc2w/5b8d), `codegen/mod.rs`,
   `qwik.rs`, `angular.rs` (5b8d escaping lane), react/solid/vue/svelte/html/preact/rsc/
   taro/stencil/webcomponent/react_native/swift target files, `docs/content/JSX-LITE.md`
   (coordinator updates after merge), docs/src/**, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Acceptance.** For each of Lit, Alpine, Liquid, Marko, template, mitosis passthrough:
   either emit the useStyle stylesheet in a valid target-appropriate way with tests, or
   leave it unimplemented and confirm/report the exact behavior and limitation for the
   docs row. Do not introduce invalid output or silent damage; for Liquid where dynamic
   style values are omitted, static CSS must still be preserved where possible. Note
   React Native/Swift have no CSS stylesheet model (report only).
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`feat(core):` / `fix(core):` /
   `test(core):`) and mention `mitosis-rs-4mh7`. Do not push. Before reporting run
   `git merge main` inside your branch; if it conflicts, stop and report the conflicted
   files instead of dropping either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): exact per-target behavior (wired vs still omitted with reason),
tests added, recommended docs wording, and the check.sh numbers.
