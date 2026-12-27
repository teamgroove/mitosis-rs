# Review fyzb project-css-fyzb

- lane: feat/project-css-fyzb → not merged
- range: git diff main...feat/project-css-fyzb      (files touched: 10)
- reviewer: fresh general subagent, read-only except this artifact
- date: 2026-12-27T05:20Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/project-css-fyzb` at tip `12d926e` with fresh `CARGO_TARGET_DIR=/tmp/opencode/cargo-target-review-fyzb`; working tree clean before and after.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok (34.69s; clean build) |
| test | cargo test --workspace | 223 tests, 223 pass, 0 fail (including 4 new project_css tests) |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 identical (6 inputs × 6 outputs: IR + react/svelte/vue/html/solid) |
| python component fingerprint | ./scripts/check-python-component.sh --source-only | ok: bundled component matches current source (fingerprint fb0827a15735, no build) |
| local paths | python3 scripts/check-no-local-paths.py | ok: no machine-local absolute paths in 60 published files |

Overall: `GREEN — mergeable.`, exit 0. `git diff --name-status main -- testdata/golden testdata/components` is empty; goldens untouched.

## Acceptance (from the bean)

- [x] A fixture project with a component importing a local .css builds into a directory where that stylesheet exists at the path the module imports — `testdata/project-css` (Card, Panel, nested Badge; targets react+solid). Reviewer-built to `/tmp/opencode/fyzb-fixture-out`: `react/src/Card.jsx` keeps `import "./card.css";` and `import "./styles/base.css";`, and `react/src/card.css` / `react/src/styles/base.css` exist; `react/src/nested/Badge.jsx` keeps `import "../shared.css";` and `import "../styles/base.css";` with `react/src/shared.css` / `react/src/styles/base.css` present; same tree under `solid/`. Copied CSS is byte-identical (sha256) to source. Default CSS-module import `panel.module.css` is emitted unchanged and copied.
- [x] A second component importing the same stylesheet does not produce a duplicate — Card (`./styles/base.css`) and Badge (`../styles/base.css`) resolve to the same `src/styles/base.css`, producing exactly one `react/src/styles/base.css` and one `solid/src/styles/base.css` (dedup key `<target>/<output_rel>` at `crates/build/src/build.rs:407`), covered by `local_stylesheets_are_copied_next_to_emitted_modules` and `duplicate_stylesheet_imports_copy_once`.
- [x] Deduplicated per target tree with relative path preserved and import specifiers not rewritten — verified in reviewer build above; discovery is AST-based (`crates/core/src/project.rs:85` `source_relative_imports`: static side-effect/named/default imports, `export ... from`, `export *`, skips type-only; only `./`/`../` returned), and `crates/build/src/build.rs:345` resolves nested `..` against the importer's directory, rejecting escape above root. Absolute (`/theme/global.css`) and package (`@scope/pkg/style.css`) specifiers are never returned by discovery, and the test `absolute_and_package_stylesheet_imports_are_left_alone` confirms they are neither copied nor rewritten. Missing relative stylesheet aborts the build (`dependency_order` reports `Missing import: ... (file not found)`; test `missing_stylesheet_import_is_reported` asserts non-zero exit and both importer/spec in stderr). Extensions css/scss/sass/less/styl/stylus are matched case-insensitively with `?`/`#` stripped for the extension check. Only stylesheets referenced by components are copied, not unreferenced repo CSS. `--dry-run` prints stylesheet paths once per target and writes no files (verified: 0 files in output dir). Scope is exactly the 10 permitted files (`crates/build/src/build.rs`, `crates/build/tests/project_css.rs`, `testdata/project-css/**`); no core/docs/.beans/scripts/golden/adapter changes, no artifacts or secrets.
- [ ] docs/content/JSX-LITE.md compatibility section loses the "imported CSS is not copied" limit — not in this lane (coordinator-owned after merge, explicitly non-blocking per task). Current wording still present at:
  - `docs/content/JSX-LITE.md:266-268`: "Imports inside a component are normally passed to the output, so a side-effect CSS import works. The CLI only moves `.ts` and `.js` files to the output directory; move the `.css` file yourself."
  - `docs/content/JSX-LITE.md:544-545`: "An imported `.css` file is referenced by the emitted module but not copied by a project build."
  Required after merge: update both to say relative imported stylesheets are copied per target while absolute/package imports remain the consumer bundler's responsibility.
- [x] Gate green — all 6 check.sh steps passed by reviewer (table above), including step 4 source fingerprint (branch touches no core/adapter source, unchanged from main).

## Findings

- P3: stylesheets imported only by non-Mitosis JS/TS files are not copied. `build.rs:649` calls `stylesheets.copy_for_component(...)` only inside the component branch; the non-Mitosis branch (`build.rs:650-684`) transpiles plain JS/TS into each target tree but never copies its relative stylesheet imports. Verified with a temp project containing `src/App.tsx` (`import './app.css';`) and `src/app.css`: build exited 0, emitted `react/src/App.js` containing `import "./app.css";`, but `app.css` was absent from the output tree. Suggested follow-up: invoke `copy_for_component` for non-component sources too (or collect stylesheet copies in a shared pass over all selected sources); missing plain-JS imports are already rejected by `dependency_order`, so the gap is only the copy for existing files.
- P3: `is_stylesheet_import` strips `?query`/`#fragment` before checking the extension (`build.rs:330`), but `resolve_relative_import_path` and `dependency_order` resolve the raw specifier, so `import './q.css?inline'` still aborts with `Missing import: ... ./q.css?inline (file not found)` (verified). This is a pre-existing resolver limitation rather than a regression, but the stripping in the new helper implies support that does not exist; either resolve the stripped path consistently or drop the stripping to avoid the misleading behavior.

## VERDICT: pass

All code acceptance criteria are met, the reviewer-run 6-step gate is green with goldens untouched and scope clean, and the two P3 edge-case findings plus the coordinator-owned docs update are non-blocking follow-ups.
