# Lane use-ref-forward-sf31 — useRef and forwardRef in IR and codegen (sf31)

## Why

`useRef` is accepted and dropped (`refs` stays empty, `ref={inputRef}` emits a dangling
identifier); `forwardRef` has no parser or IR representation at all. Bean
`mitosis-rs-sf31` carries the acceptance criteria; read the full body with
`beans show mitosis-rs-sf31`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "useRef", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-ref-forward-sf31" })`
first, then `ctx_search`.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- IR: `crates/core/src/ir.rs` (`Component.refs` and new forwarded-ref flag; new fields
  must be serde-skipped when absent so existing IR goldens stay unchanged).
- Parser/builder: `crates/core/src/builder/mod.rs` (component-body statement scanning,
  `collect_state` / `collect_hooks` area; add `useRef` collection and
  `forwardRef(...)` wrapper handling).
- Targets: `crates/core/src/codegen/*.rs` (ref and forwarded-ref emission per target).
- Fixtures/tests: `testdata/challenges/*.lite.tsx`, unit tests inside allowed files.

## Rules

1. **Allowed files.** Only touch:
   - `crates/core/src/ir.rs`
   - `crates/core/src/builder/mod.rs` (useRef / forwardRef collection only; do not alter
     hooks, `Show`, `For`, `useTarget`, `useMetadata`, context or createContext code)
   - `crates/core/src/codegen/*.rs` (ref / forwardRef emission only; do not change css
     media-query or style emission, context emission, hooks, Show/For/useTarget paths)
   - `testdata/challenges/*.lite.tsx` — new fixture(s)
   - unit tests inside allowed files.
   Do **not** touch `docs/content/JSX-LITE.md` (coordinator updates it after merge),
   `docs/src/**`, `docs/astro.config.mjs`, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Gate.** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
3. **Invariants that must survive.** Existing goldens under `testdata/golden/` stay
   byte-identical. **If a golden changes, stop and report why instead of regenerating
   it.** Existing fixture inputs stay unchanged.
4. **Docs.** Rows `useRef` (matrix) and `forwardRef` (Other checked points) in
   `docs/content/JSX-LITE.md` must move to supported (or name what remains unsupported).
   The coordinator updates docs and counts after merge; name exact target coverage and
   limitations in your report.
5. **Commit style.** Conventional prefix (`feat(core):`), English, bean id
   `mitosis-rs-sf31` in the message. Do not push. Before reporting run `git merge main`
   inside your branch; if that merge conflicts, stop and report the conflicted files
   instead of dropping either side's work. After any merge touching `crates/`, run
   `codegraph sync` where the index exists.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): fixture name, targets that emit refs/forwardRef and their idioms, any
target left unsupported with a named reason, and the check.sh numbers.
