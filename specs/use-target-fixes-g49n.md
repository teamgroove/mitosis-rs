# Lane use-target-fixes-g49n — useTarget scanner follow-ups (g49n, hqlr, lnlo)

## Why

Three P3 follow-up beans from the useTarget review are tracked as
`mitosis-rs-g49n`, `mitosis-rs-hqlr` and `mitosis-rs-lnlo`. Read each bean body with
`beans show <id>`. The lane closes the useTarget cluster while the ir.rs feature and
css cluster run in parallel, so its file set is restricted to the useTarget scanner
and target-block resolution.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "scan_use_targets", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-target-fixes-g49n" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Scanner/parser: `crates/core/src/builder/mod.rs` (`scan_use_targets` ~337-460,
  `find_matching_paren` ~198, statement collection around `useTarget` ~880).
- Resolution: `crates/core/src/codegen/mod.rs` (`resolve_target_blocks` ~132-213,
  `replace_in_value` ~184).
- Fixture/tests: `testdata/challenges/use-target.lite.tsx`, unit tests in codegen/mod.rs
  and builder/mod.rs.

## Rules

1. **Allowed files.** Only touch:
   - `crates/core/src/builder/mod.rs` (only the `useTarget` scanner/collection code;
     do not touch ref/forwardRef, createContext, style/hooks/Show/For/metadata code)
   - `crates/core/src/codegen/mod.rs` (only `resolve_target_blocks` / target-block
     helpers; do not touch general codegen or other features)
   - `testdata/challenges/*.lite.tsx`
   - unit tests inside allowed files.
   Do **not** touch `crates/core/src/ir.rs` (if an IR change seems needed, stop and ask),
   other `crates/core/src/codegen/*.rs`, `docs/content/JSX-LITE.md` (coordinator updates
   docs after merge), `docs/src/**`, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Beans and acceptance.**
   - `mitosis-rs-g49n`: nested `useTarget` calls inside a selected branch are skipped
     by `scan_use_targets` (`builder/mod.rs:436`), so a nested call can leak unresolved
     without its import. Collect nested calls or reject them with a clear error; add a
     test.
   - `mitosis-rs-hqlr`: `find_matching_paren` (`builder/mod.rs:198`) does not recognize
     regex literals, so a `)` in a regex literal can terminate a `useTarget` scan early
     and cause a confusing parse error. Handle regex literals or fail with a clear
     bounded reason; add a test.
   - `mitosis-rs-lnlo`: a standalone top-level `useTarget({...})` expression statement
     in a component body is dropped (`builder/mod.rs:793`). Collect and emit it like
     other statement-form useTarget calls, or reject/document explicitly; add a test.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):`) and mention the bean
   ids closed. Do not push. Before reporting run `git merge main` inside your branch; if
   it conflicts, stop and report the conflicted files instead of dropping either side's
   work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): one line per bean what changed, any form left unsupported with reason,
and the check.sh numbers.
