# Review sedv use-style-sedv

- lane: feat/use-style-sedv → not merged
- range: git diff main...feat/use-style-sedv      (files touched: 13)
- reviewer: fresh general subagent, read-only except this file
- date: 2026-12-27T02:20Z

## Gate, run by the reviewer itself

Run in `/home/agents/workspace/projects/mitosis-rs-wt/use-style-sedv` at tip `c2d59c4` (feature commit `457193c` plus merge of main). `git status --short` was clean before and after.

| step | command | result |
|---|---|---|
| build | cargo build --workspace --locked --bins | ok |
| test | cargo test --workspace | 140 tests, 140 pass, 0 fail |
| clippy | ./scripts/clippy.sh | ok (0 warnings with -D warnings) |
| goldens | python3 scripts/compare.py | 36/36 identical (6 components × IR + react/svelte/vue/html/solid) |

`git diff main -- testdata/golden testdata/components docs .beans scripts` is empty; recorded goldens and components are unchanged vs main.

## Acceptance (from the bean)

- [x] Builder parses `useStyle` blocks into IR (file-level and component-body calls) — `collect_style` in `crates/core/src/builder/mod.rs` populates `Ctx.style` → IR `style`, called in both the module-body and function-body loops; unit test `use_style_body_and_module_scope_populate_style` covers both scopes; missing argument, interpolated template literals, and non-literal arguments return `self.fail("style", ...)`.
- [x] Codegen per target emits the style block and attaches the class/hash the target expects — verified via the new fixture `testdata/challenges/use-style.lite.tsx` compiled with `./target/debug/mitosis-rs -t <target>`: React/Solid/Preact/RSC/Taro emit `<style>{`…`}</style>` (with the CSS template escaped in React); Vue emits `<style scoped>`; Svelte/HTML emit `<style>`; Qwik emits `useStylesScoped$(STYLES)` plus `STYLES = \`…\``; Angular emits the CSS in its `styles` array after `:host`; Stencil emits it in `styles`; webcomponent/customElement emit `<style>` into `_root.innerHTML`; `customElement` uses the same generator. Scoping is provided by the target compiler/directive for Vue/Svelte/Qwik/Angular/Stencil.
- [x] Fixture with `useStyle` renders styled output in React, Vue and Svelte at minimum — `use-style.lite.tsx` contains the expected `font-size: 12px; outline: 1px solid black;` CSS in all three outputs; unit test `use_style_emits_stylesheet_in_css_targets` also checks 9 targets × MODERN/COMPAT in `crates/core/src/codegen/mod.rs`.
- [x] Existing `css`/media-query behavior not regressed — `merge_component_style` appends `useStyle` CSS after existing stylesheet rules (tested combined with `css={{ color: "green" }}` in React/Vue/Svelte/HTML/Solid/Qwik/Angular/Stencil/webcomponent); media-query goldens stay identical.
- [x] `./scripts/check.sh` green — see gate table.
- [ ] docs/content/JSX-LITE.md row `useStyle` says *supported* — still says `missing` on the branch (`docs/content/JSX-LITE.md:536`). Per the lane instruction this is not a lane failure; coordinator must update it after merge, including the coverage/limitations wording from the findings below.
- [x] Allowed files only, no docs/.beans/scripts/goldens/components edits, no artifacts/secrets — feature commit `457193c` and branch diff touch only `builder/mod.rs` (parse + test), `codegen/{angular,css,html,mod,qwik,react,solid,stencil,svelte,vue,webcomponent}.rs` (style emission + test), and the new `testdata/challenges/use-style.lite.tsx`; working tree clean.

## Findings

- P3: Qwik does not escape the collected CSS before embedding it in the generated JS template literal `STYLES = \`…\``. A string-literal `useStyle` containing a backtick or `${` (e.g. `.a::after { content: "\`${foo}\`"; }`) produces invalid/interpolated JS in `crates/core/src/codegen/qwik.rs` (`render_css` appends `component_style` raw). React's emitter escapes these correctly; Angular's backtick style array has the same theoretical hazard. Low likelihood but should be covered with escaping or a follow-up.
- P3: Multiple `useStyle` calls overwrite each other: `collect_style` assigns `self.style = Some(css)`, so only the last call (body overrides module-level) is emitted; there is no concatenation or diagnostic. Worth deciding/documenting (or concatenating with newline) in a follow-up.
- P3: Remaining targets not wired: Lit, Alpine, Liquid, Marko, Template, Mitosis passthrough silently drop `useStyle` (component still generates, CSS absent), and React Native / Swift have no CSS stylesheet model. Coordinator should state this exact coverage and limitation in `docs/content/JSX-LITE.md` when changing the row to `supported`; these are known lane limitations, not regressions.
- P3: Tests cover the fixture in `testdata/challenges/` through the unit test and `scripts/challenges.py` corpus, but the fixture is not part of `testdata/golden`/`compare.py` and there is no negative test for the Qwik escaping/multiple-call edge cases above.

## VERDICT: pass

All bean acceptance criteria and the gate pass in the lane worktree, with only P3 edge-case/coverage findings and the explicitly coordinator-owned JSX-LITE.md row update after merge.
