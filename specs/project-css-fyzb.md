# Lane project-css-fyzb — project build copies imported stylesheets (fyzb)

## Why

Bean `mitosis-rs-fyzb` under epic `mitosis-rs-lnon`: a `.lite.tsx` may import a
stylesheet (`import './card.css'`); the emitted module keeps that import, but
`crates/build` contains no `.css` handling at all, so the output directory contains a
module importing a file that does not exist there (runtime 404). Read the bean body with
`beans show mitosis-rs-fyzb`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn` / `find` over the tree.
- Build and test output: `ctx_shell` (summary only), not raw shell.
- Large diffs: `ctx_delta`.
- Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
- In opencode: `await tools["lean-ctx"].ctx_read({ path: "/abs/file" })`,
  `ctx_search`, `ctx_shell`; structural questions via
  `await tools["codegraph"].codegraph_explore({ query: "project build import css output path", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/project-css-fyzb" })`
  first, then `ctx_search`; after edits run `codegraph sync` in the worktree.
If the spawned agent has no ctx tools at all, stop and report it instead of reading raw.

## Where the code is

- `crates/build/src/build.rs` — main project build (walk files, transpile/emit loop
  ~430-560, config/dest layout); `crates/build/src/**` helpers; tests under
  `crates/build/tests/`.
- Existing import parsing helper in `crates/core/src/project.rs`
  (`source_relative_imports` ~85, public) can be reused read-only; do not edit core.
- New fixture project `testdata/project-css/**` (component(s) importing local `.css`,
  config with targets/dest); tests `crates/build/tests/project_css.rs` or in existing
  build tests.

## Rules

1. **Allowed files.** Touch only:
   - `crates/build/src/**` (stylesheet import collection/copy/dedup; preserving relative
     path next to emitted module per target).
   - `crates/build/tests/**` (new `project_css.rs` or additions in an existing test file;
     do not break existing tests/fixtures).
   - `testdata/project-css/**` (new fixture project; existing testdata/project and
     project-tree stay unchanged).
   Do **not** touch `crates/core/**`, docs/content/JSX-LITE.md (coordinator updates
   compatibility section after merge), docs/src/**, `.beans/**`, `scripts/check.sh`,
   `testdata/golden/**`, `testdata/components/**`, adapters/python artifact (gate step 4
   prints expected NOTE on feature branches; never refresh/merge the artifact).
2. **Acceptance.** While building a project, collect each component's relative
   stylesheet imports (e.g. `./card.css`, `./styles/base.css`, `../shared.css`) and copy
   those files into the output directory under the relative path the emitted import
   expects for each target (do not rewrite import specifiers). Deduplicate: two
   components importing `./styles/base.css` produce one copy per output tree; missing
   imported local CSS produces a clear error (or at least is not silently ignored — state
   behavior). Leave absolute paths and package imports (`@scope/pkg/style.css`) alone —
   they belong to the consumer's bundler; document/report that rule. Side-effect and
   named/default CSS imports both handled if present. Fixture project with a component
   importing a local `.css` builds into a directory where that stylesheet exists at the
   imported relative path; second component importing same stylesheet produces no
   duplicate; test asserts file existence/content and layout; existing build tests and
   goldens stay identical.
3. **Gate:** `./scripts/check.sh` must be green all 6 steps (build, tests, clippy
   `-D warnings`, goldens, Python wasm source NOTE on branch, no machine-local paths).
   If shared CARGO_TARGET_DIR has stale paths from deleted worktrees, rerun with fresh
   `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-fyzb`. Paste step results.
4. **Commit** in English with conventional prefix (`feat(build):` / `fix(build):`) and
   mention `mitosis-rs-fyzb`. Do not push. Before reporting run `git merge main` inside
   your branch; if it conflicts, stop and report the conflicted files instead of dropping
   either side's work.

## Report

Call `horch done` with one short paragraph, no backticks or `$()` (the pane shell
evaluates them): copy path/dedup behavior, missing/absolute/package handling, fixture and
test results, docs compatibility wording, and check.sh numbers.
