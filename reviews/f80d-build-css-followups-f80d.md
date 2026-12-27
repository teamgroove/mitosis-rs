# Review f80d build-css-followups-f80d

- lane: feat/build-css-followups-f80d → not merged
- range: git diff main...feat/build-css-followups-f80d      (files touched: 2)
- reviewer: fresh general subagent, read-only except this artifact
- date: 2026-12-27T05:50Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/build-css-followups-f80d` at tip `54041de`, working tree clean before/after.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 231 tests, 231 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py | 36/36 checks identical |
| fingerprint | bundled Python component check | ok, matches current source (ae1856b7a391) |
| published paths | no machine-local paths check | ok, 60 published files clean |

Overall gate: GREEN — mergeable. `git diff main...HEAD` touched only `crates/build/src/build.rs` and `crates/build/tests/project_css.rs`; `testdata/goldens`, `testdata/components`, `crates/core`, docs, `.beans`, scripts, components, adapters unchanged vs main; no artifacts or secrets.

## Acceptance (from the bean)

- [x] f80d: non-Mitosis JS/TS stylesheet imports copied into target trees — `execute` now calls `stylesheets.copy_for_component(rel, source, &targets, &mut failures)` in the non-component branch (`build.rs:731-733`); test `non_mitosis_stylesheets_are_copied` asserts `react/src/App.js` plus `react/src/app.css`, and fails on pre-fix main (only `shared.css` present).
- [x] f80d: dedup with component copies — shared `StylesheetCopies.copied` keyed per `<target>/<output path>`; test has `App.tsx` and `Card.lite.tsx` both import `./shared.css` and asserts exactly one copy.
- [x] f80d: missing files still rejected — shared helper reports missing stylesheet for non-Mitosis sources; `missing_stylesheet_import_in_non_mitosis_source_is_reported` passes.
- [x] f80d: absolute/package untouched — only `source_relative_imports` relative specs reach copy; existing `absolute_and_package_stylesheet_imports_are_left_alone` passes.
- [x] f80d: test would fail before — verified in a temporary /tmp clone of pre-fix main with the new test file: `non_mitosis_stylesheets_are_copied` FAILED (`app.css` absent).
- [x] v5wk: queried/fragment stylesheet existence/copy resolved against stripped path — `strip_specifier_query` used by `is_stylesheet_import`, `copy_for_component`, and `register_queried_stylesheet_paths`; `register_queried_stylesheet_paths` adds existing stripped file under the verbatim queried specifier so `dependency_order` resolves it without creating a dependency edge.
- [x] v5wk: emitted specifier unchanged — copy never rewrites source; test asserts `./q.css?inline`, `./q.css#frag`, and plain `./q.css` remain in emitted `App.jsx`.
- [x] v5wk: plain `./card.css` copied once / queried specs copied once — dedup key strips query, test asserting only one `react/src/q.css` for three specifiers passes.
- [x] v5wk: genuinely missing queried file fails — `missing_queried_stylesheet_import_is_reported` passes; `queried_stylesheet_imports_copy_the_stripped_file_once` fails on pre-fix main with `Missing import: src/App.lite.tsx imports ./q.css?inline`.
- [x] Lane evidence: `cargo test -p mitosis-rs-build --test project_css` → 8 passed, 0 failed. Non-stylesheet queried imports (e.g. `data.json?raw`) remain a known limitation outside this lane's scope.

## Findings

- None (no P1/P2/P3).

## VERDICT: pass

Both f80d and v5wk acceptance criteria are met, pre-fix tests fail as expected, scope is clean, and all six gate steps pass at 54041de.
