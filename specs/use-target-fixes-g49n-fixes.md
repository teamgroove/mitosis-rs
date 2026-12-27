# Lane use-target-fixes-g49n fixes — scanner edge cases (g49n, hqlr, lnlo)

## Why

The fresh review of feat/use-target-fixes-g49n failed:
`reviews/g49n-use-target-fixes-g49n.md`. Gate is green and direct nested/standalone
rejections work, but two P2 scanner edges remain. Fix them in the same lane worktree
and branch. Beans: `mitosis-rs-g49n`, `mitosis-rs-hqlr`, `mitosis-rs-lnlo`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "slash_starts_regex", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-target-fixes-g49n" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Findings to fix

1. **P2 g49n — nested useTarget in template-literal interpolation leaks unresolved.**
   `scan_use_targets` skips backticks wholesale (`builder/mod.rs:786-798`), so the
   recursive nested-call check at `builder/mod.rs:844-850` sees no nested call in a
   template literal branch, and the selected branch emits an unimported `useTarget(...)`
   with exit 0. Reproduce with a branch like
   `` react: `${useTarget({ react: 'inner', default: 'inner default' })}` `` for
   `-t react`. Collect the nested call properly or reject it explicitly with a clear
   error; add a regression test.
2. **P2 hqlr — regex literal after a line comment misclassified as division.**
   `slash_starts_regex` (`builder/mod.rs:506-538`) skips whitespace across the newline
   before the backward `//` check, so a regex `/a\)b/` on the line after a `// leading
   comment` is treated as division; the scan ends at the escaped `)` and fails with
   `invalid useTarget options: Unterminated regular expression`. Handle line/block
   comments correctly in the backward scan (or scan a comment-stripped view), add a
   regression test with a comment line before the regex branch.
3. **P3 hqlr — add character-class regex test.** The new scanner test only covers
   escaped parens `/a\)b/`; add an automated case with a character class like `/[)]/`
   so `in_class` handling cannot regress silently.

The docs row for `useTarget` is coordinator-owned (do not edit `docs/content/JSX-LITE.md`).

## Allowed files and rules

1. **Allowed files:** `crates/core/src/builder/mod.rs` (only the `useTarget`
   scanner/collection code; keep changes localized; do not touch ref/forwardRef,
   createContext, style/hooks/Show/For/metadata code),
   `crates/core/src/codegen/mod.rs` (only target-block resolution if needed),
   unit tests inside allowed files, `testdata/challenges/*.lite.tsx` if a fixture is
   needed. Do not touch `ir.rs`, other codegen files, docs, `.beans`, scripts, goldens,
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
evaluates them): what changed for each P2/P3, any form still unsupported with reason,
and the check.sh numbers.
