# Review kws4 docs-architecture-kws4

- lane: feat/docs-architecture-kws4 (7f837b2) → not merged
- range: git diff main...feat/docs-architecture-kws4 (files touched: 5)
- reviewer: fresh general subagent, fresh context, read-only (wrote only this file)
- date: 2026-12-29T14:50Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/docs-architecture-kws4` with
`env -u CARGO_TARGET_DIR ./scripts/check.sh` (step 0/7 rebuilt the workspace bins before
steps 5/7 use them); docs run in `docs/`.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins (step 0/7) | ok |
| test | cargo test --workspace (step 1/7) | 260 tests, 260 pass, 0 fail |
| clippy | ./scripts/clippy.sh (step 2/7) | ok, 0 warnings with -D warnings |
| goldens | python3 scripts/compare.py (step 3/7) | 36/36 identical (6 components × IR/react/svelte/vue/html/solid) |
| python component | ./scripts/check-python-component.sh --source-only (step 4/7) | ok, fingerprint 3e6539f89193 |
| types | ./scripts/check-types.sh (step 5/7) | ok (react, solid, vue, svelte, angular accepted; wrong usage rejected) |
| local paths | python3 scripts/check-no-local-paths.py (step 6/7) | ok, 122 published files |
| full gate | env -u CARGO_TARGET_DIR ./scripts/check.sh | GREEN, exit 0 |
| docs build | cd docs && npm run build | exit 0, 14 pages built (incl. /docs/architecture/index.html) |

Worktree `git status --porcelain` was empty before the gate and after the docs build; only
ignored `docs/.astro/`, `docs/dist/`, `docs/node_modules/`, `docs/public/playground/`,
`docs/src/generated/` exist. No docs build artifact is tracked. Main checkout status was
empty before writing this file.

## Acceptance (from the bean)

- [x] New `docs/content/ARCHITECTURE.md` with frontmatter `title`, `description`,
  `group: Guide`, `order: 1` — present (204 lines). Guide orders are `0..5` with no
  duplicate: JSX-LITE 0, ARCHITECTURE 1, BUILD 2, ADAPTERS 3, ADAPTER-TESTS 4, COMPAT 5.
  Changed order lines: `BUILD.md` 1→2, `ADAPTERS.md` 2→3, `ADAPTER-TESTS.md` 3→4,
  `COMPAT.md` 4→5; JSX-LITE untouched.
- [x] Content present: purpose paragraph, six-crate map with responsibility/deps/depended-on,
  Rust pipeline naming real modules/types, two fenced ASCII (`text`) diagrams, "Where do I
  change X?" table (add target, prop type, CLI, packaging, validation rule), non-goals/known
  limits. No Mermaid, no PNG.
- [x] Accuracy verified against source: crate manifests match the page's per-crate
  `[dependencies]` lists — core: oxc_allocator/ast/parser/span, serde, serde_json; cli:
  core, serde_json; build: core, oxc_allocator/ast/codegen/parser/semantic/span/transformer,
  serde, serde_json; component: core, serde_json, wit-bindgen; validate: core,
  oxc_allocator/parser/span; edge: axum, tokio, core, serde_json. Only internal edge is
  every leaf → core, matching the diagram. Pipeline claims confirmed via source/outline:
  builder `build_with_file_mode` parses TSX with oxc and builds `ir::Component` in one pass
  (no separate component parser; `parse.rs` exports only `outline`), returns
  `serde_json::Value`, codegen consumes `&Value`; `generate`, `generate_types`,
  `type_sidecar_path`, `Options::{MODERN,COMPAT}`, `props_interface`,
  `emit_declaration_for`, target modules (`react.rs`, `svelte.rs`, `vue.rs`, `solid.rs`,
  `react_native.rs`, `webcomponent.rs`) all exist; `TARGETS` has 21 entries (test asserts
  21); `project::SUPPORTED_TARGETS` is react/svelte/vue/html/solid and
  `crates/build/src/build.rs` exempts angular; validate/export/edge/build symbol lists
  match outlines; `wit/compiler.wit` exports the four compile functions.
- [x] Every path token exists: 32/32 backticked `crates/…`, `packaging/…`, `scripts/…`,
  `wit/…` paths checked with `os.path.exists`/glob = OK (the crate diagram's
  `crates/core/src/codegen/*.rs` wildcard resolves too).
- [x] Numbers measured: 21 targets confirmed from `TARGETS` (len 21, codegen test asserts
  21); six crates from root `Cargo.toml` members and `crates/`.
- [x] Lane reports real pipeline differences: the page states no separate component parse
  stage (builder parses TSX and builds IR in one pass; `parse.rs` only CLI outline), that
  state after the builder is `serde_json::Value` rather than typed `ir::Component`, and the
  narrower project target list plus angular exemption in build. Stale `BUILD.md` crate
  count and target-list duplication are reported below as findings.
- [x] Scope respected: diff touches exactly 5 files — new `docs/content/ARCHITECTURE.md`
  plus four one-line `order:` changes. No code, goldens, components, `.beans`, scripts,
  adapters, or `check.sh` changes; `git diff main...feat/docs-architecture-kws4 --
  testdata` is empty. Commit `7f837b2` is conventional with bean id in body; not pushed.
- [x] `./scripts/check.sh` green (all 7 steps) and `cd docs && npm run build` exit 0.

## Findings

- P3: `docs/content/BUILD.md:11` still says "three crates" while the workspace has six
  (`Cargo.toml` members and `crates/{core,cli,build,component,validate,edge}`). Outside this
  lane's allowed file set, so correctly left unfixed; needs a follow-up docs bean.
- P3: Target lists are duplicated and already drifted. `crates/validate/src/lib.rs`
  `TARGETS` has 16 entries, missing `alpine`, `liquid`, `mitosis`, `swift`, `template`
  relative to the 21-entry `codegen::TARGETS` (CLI and component each also hold a 21-entry
  copy, currently equal to codegen). `validate_output` still returns the skip marker for
  those names via `NICHT_JS_GEPRUEFT`, but the validate binary never enumerates them and
  rejects `--target alpine` as unknown, so the page's "skipped by the validity gate"
  sentence holds only for `validate_output` directly. Consolidate on `codegen::TARGETS`
  (or clarify the page wording) in a follow-up bean.
- P3: The crate diagram does not draw `crates/edge` as a box; its "also depends on core"
  arrow sits under the `crates/cli` column, so it can visually read as edge→cli even though
  the label says core. A separate edge box with an arrow to core would remove the ambiguity.
- P3: `IR` sentence in `ARCHITECTURE.md` ("Structs use camelCase serde names and preserve
  unknown fields in flattened `extra` maps") overstates one detail: `Types` and `PropField`
  have camelCase serde names but no flattened `extra` map, so unknown fields there are not
  preserved. The other IR structs do have `#[serde(flatten)] extra`.

## VERDICT: pass

All required content, path/manifest/type accuracy, scope, goldens, the 7-step gate, and the
docs build (exit 0, 14 pages) pass; only P3 documentation/diagram follow-ups remain.
