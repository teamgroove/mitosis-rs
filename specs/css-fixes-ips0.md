# Lane css-fixes-ips0 — css review follow-ups (ips0, r4ua, pjt6, vc73)

## Why

Four P3 follow-up beans from the ulv4/css-media review are tracked as `mitosis-rs-ips0`,
`mitosis-rs-r4ua`, `mitosis-rs-pjt6` and `mitosis-rs-vc73`. Read each bean body with
`beans show <id>`. The lane closes the css cluster while the ir.rs feature and
useTarget cluster run in parallel, so its file set is restricted to css/style emission
and fixtures.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "parse_hoist_style", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/css-fixes-ips0" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- Shared css parser/hoister: `crates/core/src/codegen/css.rs` (`parse_hoist_style`
  ~252, `merge_generated_class` ~332, `hoist_media_css` ~619, unit tests ~638-940).
- Non-React/Solid style collectors and emitters:
  `crates/core/src/codegen/{alpine,angular,html,liquid,lit,marko,qwik,stencil,svelte,template,vue,webcomponent}.rs`.
- Fixtures: `testdata/challenges/media-query.lite.tsx` and
  `media-query-dynamic.lite.tsx`.

## Rules

1. **Allowed files.** Only touch:
   - `crates/core/src/codegen/css.rs`
   - `crates/core/src/codegen/{alpine,angular,html,liquid,lit,marko,qwik,stencil,svelte,template,vue,webcomponent}.rs`
     (style-emission functions only; do not touch ref/forwardRef, createContext,
     useTarget, hooks, Show, For or metadata code)
   - `testdata/challenges/*.lite.tsx` — new or extended css fixtures
   - unit tests inside allowed files.
   Do **not** touch `crates/core/src/builder/mod.rs`, `crates/core/src/ir.rs`,
   `crates/core/src/codegen/mod.rs`, `crates/core/src/codegen/react.rs`,
   `crates/core/src/codegen/solid.rs`, `docs/content/JSX-LITE.md` (coordinator updates
   docs after merge), `docs/src/**`, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Beans and acceptance.**
   - `mitosis-rs-ips0`: dynamic values inside a nested media block are silently dropped
     (`parse_hoist_style` ignores `_nested_dynamic` at `css.rs:261`). Reject explicitly
     with a clear error or preserve/document with a test; do not leave a silent drop.
   - `mitosis-rs-r4ua`: merged dynamic class uses plain string concatenation, so
     `class={props.cls}` with `undefined`/`null` yields literal `undefined`/`null`
     class tokens (`css.rs:365-373`). Guard optional class values in React/Solid hoisted
     class expression.
   - `mitosis-rs-pjt6`: non-React/Solid targets duplicate class attributes when css +
     dynamic class combine (Svelte/Vue/HTML/Qwik/Stencil etc.) and still emit literal
     dynamic css values (`color: props.color;`) in stylesheets. Fix class merging and
     valid handling of dynamic css values in the allowed target files, or where a form
     cannot be expressed, note it clearly in the report with the target named.
   - `mitosis-rs-vc73`: automated coverage omits `testdata/challenges/media-query.lite.tsx`
     and `media-query-dynamic.lite.tsx` and omits Swift behavior. Add fixture-driven
     tests/assertions (and Swift behavior coverage) in the allowed files.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):` / `test(core):`) and
   mention the bean ids closed. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): one line per bean what changed, any target/form left unsupported with a
named reason and recommended docs wording, and the check.sh numbers.
