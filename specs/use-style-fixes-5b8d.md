# Lane use-style-fixes-5b8d — useStyle follow-ups (5b8d, sc2w, 4mh7)

## Why

Three P3 follow-up beans from the useStyle review are tracked as
`mitosis-rs-5b8d`, `mitosis-rs-sc2w` and `mitosis-rs-4mh7`. Read each bean body with
`beans show <id>`. Close the remaining useStyle edge cases while keeping existing
goldens byte-identical.

## Read with lean-ctx — mandatory

In opencode the ctx servers are reached through the `execute` tool, for example
`await tools["lean-ctx"].ctx_read({ path: "/abs/file.rs" })`,
`await tools["lean-ctx"].ctx_search({ pattern: "collect_style", path: "/abs/repo" })`,
`await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" })`.
For structural questions use `await tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/use-style-fixes-5b8d" })`
first, then `ctx_search`. After edits run `codegraph sync` in the worktree.

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.

If the spawned agent has no ctx tools at all, stop and report it instead of reading raw:
that is a misconfigured lane, not a licence to burn context.

## Where the code is

- `crates/core/src/builder/mod.rs` (`collect_style` ~1633-1675).
- `crates/core/src/codegen/css.rs` (`component_style` ~355, `merge_component_style`
  ~390).
- `crates/core/src/codegen/qwik.rs` (`render_css`, `useStylesScoped`), `angular.rs`
  (styles array), and the targets named in 4mh7: `lit.rs`, `alpine.rs`, `liquid.rs`,
  `marko.rs`, `template.rs`, `mitosis.rs`.
- Existing fixture: `testdata/challenges/use-style.lite.tsx`; tests in
  `crates/core/src/codegen/mod.rs` (`use_style_emits_stylesheet_in_css_targets`).

## Rules

1. **Allowed files (exact functions).** Only touch:
   - `crates/core/src/builder/mod.rs` — only `collect_style` and its direct helpers
     (do not touch createContext, useTarget, refs, hooks, Show/For/style paths).
   - `crates/core/src/codegen/css.rs` — only `component_style`,
     `merge_component_style` and useStyle-related helpers.
   - `crates/core/src/codegen/{qwik,angular,lit,alpine,liquid,marko,template,mitosis}.rs`
     — only useStyle/style emission functions for these targets.
   - `testdata/challenges/*.lite.tsx` — new fixture(s) only; keep existing
     `use-style.lite.tsx` input unchanged.
   - unit tests inside allowed files.
   Do **not** touch `ir.rs`, other codegen target files (react/solid/vue/svelte/html/
   preact/rsc/taro/stencil/webcomponent), `docs/content/JSX-LITE.md` (coordinator
   updates docs after merge), docs/src/**, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`.
2. **Beans and acceptance.**
   - `mitosis-rs-5b8d`: escape useStyle CSS in Qwik and Angular template literals /
     styles arrays so a backtick or `${` sequence in the CSS cannot produce invalid or
     interpolated JS (escape like React's emitter or reject clearly); add unit tests.
   - `mitosis-rs-sc2w`: multiple `useStyle` calls currently overwrite (`self.style =
     Some(css)`); concatenate them (module-level + body order) or reject with a clear
     diagnostic; add a test covering module-level plus body `useStyle`.
   - `mitosis-rs-4mh7`: Lit, Alpine, Liquid, Marko, template and mitosis passthrough
     silently drop `useStyle`; React Native and Swift have no stylesheet model. Either
     wire useStyle for targets where it is straightforward/valid (within allowed files)
     or verify and report exact behavior/limits for the docs row; do not leave new
     silent damage. Report exact per-target behavior.
3. **Gate:** `./scripts/check.sh` must be green (build, tests, clippy `-D warnings`,
   goldens, no machine-local paths). Paste the step results in your report.
4. **Existing goldens must stay byte-identical.** If a golden changes, stop and report
   why instead of regenerating it. Existing fixture inputs stay unchanged.
5. **Commit** in English with conventional prefix (`fix(core):` / `test(core):`) and
   mention the bean ids. Do not push. Before reporting run `git merge main` inside your
   branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): what changed for 5b8d/sc2w, exact per-target coverage for 4mh7,
recommended docs wording, and the check.sh numbers.
