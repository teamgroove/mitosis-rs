# Lane create-context-7c6o — compile createContext and *.context.lite.ts (7c6o)

## Why

`createContext` has no builder handling, and `is_component_path` accepts only `.lite.tsx` /
`.lite.jsx`, so a `*.context.lite.ts` file is never compiled at all. Bean
`mitosis-rs-7c6o` carries the acceptance criteria; read the full body with
`/home/agents/.local/bin/beans show mitosis-rs-7c6o`.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "createContext", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Project discovery: `crates/core/src/project.rs` (`is_component_path` ~60,
  `compile_project` ~234).
- Parser/builder: `crates/core/src/builder/mod.rs` (context collection around
  `collect_context` / `collect_set_context`, ~762-850; `build_with_file_mode`).
- IR: `crates/core/src/ir.rs` (`Context`, `Component`).
- Targets: `crates/core/src/codegen/*.rs` (react, vue, svelte, solid, html and others).
- Fixtures and tests: `testdata/challenges/*.lite.tsx`, new fixture project under
  `testdata/project-context/`, `crates/build/tests/project_context.rs`.

## Rules

1. **Allowed files.** Only touch:
   - `crates/core/src/project.rs`
   - `crates/core/src/builder/mod.rs` (createContext parsing/registration only; do not
     change hooks, `Show`, `For`, `useTarget`, `useMetadata`, `useRef` or `useStyle`)
   - `crates/core/src/ir.rs` (context-related fields only; keep existing IR goldens
     unchanged — new fields must be serde-skipped when empty)
   - `crates/core/src/codegen/*.rs` (target context primitive emission only; do not edit
     the css style/media-query code in `codegen/css.rs` or the style-emission functions —
     another lane is touching those)
   - `testdata/project-context/**` (new fixture project), `testdata/challenges/*.lite.tsx`
   - `crates/build/tests/project_context.rs` (new test), unit tests inside allowed files.
   Anything else is a question to the coordinator, not an edit. Do **not** touch
   `docs/content/JSX-LITE.md` (coordinator updates it after merge), `docs/src/**`,
   `docs/astro.config.mjs`, `.beans/**`, `scripts/check.sh`, `testdata/golden/**`,
   `testdata/components/**`.
2. **Gate.** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
3. **Invariants that must survive.** Recording goldens under `testdata/golden/` stay
   byte-identical. **If a golden changes, stop and report why instead of regenerating
   it.** Existing fixture inputs stay unchanged.
4. **Docs.** Row `createContext` in `docs/content/JSX-LITE.md` must move from *missing* to
   *supported* (or name what remains unsupported); the coordinator updates the row and
   counts after merge, so mention the exact target coverage and any limitation in your
   report.
5. **Commit style.** Conventional prefix (`feat(core):`), English, bean id
   `mitosis-rs-7c6o` in the message. Do not push. Before reporting, run `git merge main`
   inside your branch; if that merge conflicts, stop and report the conflicted files
   instead of dropping either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them). Name the fixture project, the five targets that build, the context
primitive emitted per target, any target left unsupported with a named reason, and the
check.sh numbers.
