# Lane context-fixes-z49h — createContext reactive/top-level/computed-key fixes (z49h, cc73)

## Why

Two P3 follow-up beans from the createContext review are tracked as
`mitosis-rs-z49h` and `mitosis-rs-cc73`. Read each bean body with `beans show <id>`.
The lane runs while the ir.rs-heavy useStyle lane is active, so it must not touch
`ir.rs`; its file set is cut to the createContext parsing/rendering functions.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "parse_context_module", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/context-fixes-z49h" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- Context parser: `crates/core/src/builder/mod.rs` (`parse_context_module` ~191-330
  and its context-object helpers only).
- Context rendering: `crates/core/src/codegen/mod.rs` (`is_context_module`,
  `dedent_context_code`, `render_context_key`, `render_context_object`,
  `context_name_from_path` ~219-330).
- Context primitives: `crates/core/src/codegen/{svelte,vue,react,solid}.rs` context
  emission functions only.
- Fixture/tests: `testdata/project-context/**`, `testdata/challenges/*.lite.tsx`, unit
  tests in allowed files.

## Rules

1. **Allowed files (exact functions).** Only touch:
   - `crates/core/src/builder/mod.rs` — only `parse_context_module` and context object
     parsing helpers; do NOT touch useStyle, useRef/forwardRef, useTarget, hooks,
     Show, For or style paths.
   - `crates/core/src/codegen/mod.rs` — only createContext rendering helpers listed
     above; do NOT touch `resolve_target_blocks` or other codegen.
   - `crates/core/src/codegen/{svelte,vue,react,solid}.rs` — only createContext /
     useContext / setContext emission functions (context primitive and Svelte
     reactive store/consumer); do NOT touch style/css, refs, For, hooks or useTarget.
   - `testdata/project-context/**`, `testdata/challenges/*.lite.tsx`
   - unit tests inside allowed files.
   Do **not** touch `crates/core/src/ir.rs` (if an IR change seems needed, stop and
   ask), `crates/core/src/project.rs`, `docs/content/JSX-LITE.md` (coordinator updates
   docs after merge), `docs/src/**`, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Beans and acceptance.**
   - `mitosis-rs-z49h`: `createContext({...}, { reactive: true })` only affects Svelte
     `writable`, is ignored by React/Solid/Vue, and Svelte consumers still call
     `setContext(key, plainObject)` rather than a writable store. Make the behavior
     consistent across allowed targets or reject/document clearly; add tests. Note
     docs wording in your report for the coordinator.
   - `mitosis-rs-cc73`: top-level declarations/imports in a context module are dropped
     and computed keys are flattened to literal strings, so references can become
     undefined. Preserve declarations/imports or reject those forms explicitly with a
     clear error; computed keys must be preserved or rejected, never silently
     flattened. Add tests.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):` / `feat(core):`) and
   mention the bean ids. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): one line per bean what changed, target coverage and limitations,
recommended docs wording, and the check.sh numbers.
