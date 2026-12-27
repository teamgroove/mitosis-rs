# Lane use-style-sedv — useStyle emits a stylesheet (sedv)

## Why

`useStyle` calls vanish: no builder handling and no emitted stylesheet, so styled
components render unstyled (only Qwik's internal `useStylesScoped$` exists). Bean
`mitosis-rs-sedv` carries the acceptance criteria; read the full body with
`beans show mitosis-rs-sedv`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "useStyle", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-style-sedv" })`
first, then `ctx_search`.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Parser/builder: `crates/core/src/builder/mod.rs` (component-body statement scanning,
  near `collect_state` / `collect_hooks`; parse `useStyle(...)` calls, both inside the
  component body and file-level calls).
- IR: `crates/core/src/ir.rs` (add fields with serde skip when empty so existing IR
  goldens stay unchanged).
- Targets: `crates/core/src/codegen/*.rs` (react, vue, svelte at minimum; reuse the
  existing style helpers in `codegen/css.rs` where they fit; do not regress media-query
  or flat `css` emission).
- Fixtures/tests: `testdata/challenges/*.lite.tsx`, unit tests inside allowed files.

## Rules

1. **Allowed files.** Only touch:
   - `crates/core/src/ir.rs`
   - `crates/core/src/builder/mod.rs` (useStyle parsing only; do not alter hooks,
     `Show`, `For`, `useTarget`, `useMetadata`, `useRef`/`forwardRef`, context code)
   - `crates/core/src/codegen/*.rs` (style/useStyle emission only; preserve existing
     media-query and flat-css behavior; do not change context/ref/hook/Show/For code)
   - `testdata/challenges/*.lite.tsx` — new fixture
   - unit tests inside allowed files.
   Do **not** touch `docs/content/JSX-LITE.md` (coordinator updates it after merge),
   `docs/src/**`, `docs/astro.config.mjs`, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Gate.** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
3. **Invariants that must survive.** Existing goldens under `testdata/golden/` stay
   byte-identical. **If a golden changes, stop and report why instead of regenerating
   it.** Existing fixture inputs stay unchanged.
4. **Docs.** Row `useStyle` in `docs/content/JSX-LITE.md` must move from *missing* to
   *supported* (or name what remains unsupported). The coordinator updates docs and
   counts after merge; name exact target coverage and limitations in your report.
5. **Commit style.** Conventional prefix (`feat(core):`), English, bean id
   `mitosis-rs-sedv` in the message. Do not push. Before reporting run `git merge main`
   inside your branch; if that merge conflicts, stop and report the conflicted files
   instead of dropping either side's work. After any merge touching `crates/`, run
   `codegraph sync` where the index exists.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): fixture name, style/class mechanism per target, targets left
unsupported with a named reason, and the check.sh numbers.
