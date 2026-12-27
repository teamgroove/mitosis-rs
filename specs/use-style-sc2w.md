# Lane use-style-sc2w — multiple useStyle calls overwrite each other (sc2w)

## Why

Bean `mitosis-rs-sc2w` (P3 from the useStyle review): `collect_style` in
`crates/core/src/builder/mod.rs` assigns `self.style = Some(css)`, so multiple `useStyle`
calls overwrite each other (body overrides module-level) instead of combining. Read the
bean body with `beans show mitosis-rs-sc2w`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "collect_style", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-style-sc2w" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `crates/core/src/builder/mod.rs` — `collect_style` ~1633-1675 and direct helpers.
- `crates/core/src/codegen/css.rs` — `component_style` / `merge_component_style`
  (consumer of IR `style`; likely no change needed).
- `testdata/challenges/use-style.lite.tsx`; builder unit tests at the bottom of
  `builder/mod.rs`; `codegen/mod.rs` `use_style_emits_stylesheet_in_css_targets` test.

## Rules

1. **Allowed files (exact functions).** Only touch:
   - `crates/core/src/builder/mod.rs` — only `collect_style` and its direct style
     accumulation helper + unit tests. Do NOT touch useRef/forwardRef, createContext,
     useTarget, hooks, Show, For or useStyle emission in other targets.
   - `crates/core/src/codegen/mod.rs` — only the existing `use_style_*` test function if
     an assertion is needed.
   - unit tests inside allowed files; no new challenge fixture unless needed (do not
     modify existing `testdata/challenges/use-style.lite.tsx` input).
   Do **not** touch `ir.rs`, any other codegen target file (`qwik.rs`/`angular.rs` are
   another lane's escaping work), `docs/content/JSX-LITE.md` (coordinator updates docs
   after merge), docs/src/**, `.beans/**`, `scripts/check.sh`, `testdata/golden/**`,
   `testdata/components/**`.
2. **Acceptance.** Multiple `useStyle(...)` calls must not overwrite each other:
   concatenate them with a newline in deterministic order (module-level/call order then
   body order, as collected) or reject explicitly with a clear diagnostic. Add tests
   covering a module-level call plus a component-body call and two body calls; report
   the exact behavior.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):` / `test(core):`) and
   mention `mitosis-rs-sc2w`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what changed, ordering/concatenation behavior, tests added, and the
check.sh numbers.
