# Lane docs-architecture-kws4 — architecture page (kws4)

## Why

René, 2026-12-29: "in mitosis-rs docs hätte ich gerne noch eine erklärung und struktur-diagramm, wie
die codebase aufgebaut ist und wie es funktional gebaut ist innerhalb von rust."

Today `docs/content/` explains behaviour (BUILD, ADAPTERS, ADAPTER-TESTS, COMPAT, JSX-LITE) but not
structure. Someone opening `crates/` sees six crates and has to guess the flow. Bean:
`beans show mitosis-rs-kws4`.

## Read with lean-ctx — mandatory

- Files: `ctx_read` / `ctx_multi_read`, never `cat` / `head` / `sed -n`.
- Searches: `ctx_search`, never `grep -rn`. There is no `ctx_grep`.
- Build/test output: `ctx_shell` (summary only).
- Structure: `ctx_outline`, `ctx_callers`, `ctx_impact`, then
  `tools["codegraph"].codegraph_explore({ query: "...", projectPath: "/home/agents/workspace/projects/mitosis-rs-wt/docs-architecture-kws4" })`.
- Raw `grep` only when ctx cannot answer.

If the `ctx_*` tools are missing: **stop and report**.

## Deliverable

New page `docs/content/ARCHITECTURE.md`, frontmatter matching the collection schema:
`title`, `description`, `group: Guide`, `order: 1`. Because that slot is taken by BUILD, renumber the
Guide pages (BUILD 2, ADAPTERS 3, ADAPTER-TESTS 4, COMPAT 5) and list the four changed lines in the
report. JSX-LITE stays 0.

## Required content

1. **One paragraph of purpose** — what the project does, in the vocabulary the docs already use.
2. **Crate map** — for each of `crates/{core,cli,build,component,validate,edge}`: responsibility in
   two sentences, what it depends on, what depends on it. Direction of dependencies must come from
   the actual `Cargo.toml` files, not from intuition.
3. **The Rust pipeline** — the functional path through the code: input (JSX-Lite) → parse → builder →
   IR → codegen per target → emit → CLI/build orchestration. Name the real modules and the real types
   that carry state between stages (verify each with `ctx_outline` or `codegraph_explore`). Where a
   stage is more than one module, say which module owns what.
4. **Structure diagram** — ASCII box diagram of the crates and dependency arrows, in a fenced code
   block. A second ASCII diagram for the data flow with the stage names on the arrows. No Mermaid,
   no generated PNG: the site has neither, and a picture that drifts from the code is worse than
   none.
5. **"Where do I change X?"** — a short table: add a target, change a prop type, touch the CLI, touch
   packaging, add a validation rule. Each row names the file(s).
6. **Non-goals / known limits** — what the architecture deliberately does not do (e.g. no plugin
   system, no runtime, whatever is actually true). Do not invent limits; if unsure, leave it out.

## Rules

1. **Allowed files:** `docs/content/ARCHITECTURE.md` (new), the frontmatter `order:` lines of
   `docs/content/{BUILD,ADAPTERS,ADAPTER-TESTS,COMPAT}.md`. Anything else is a question.
2. **Accuracy over completeness.** Every crate, module, type, path and number in the page must be
   verified in this session. If a stage does not fit the assumed pipeline, describe what is actually
   there and say so in the report — the page must not flatter a design that does not exist.
3. **Diagram must match the Cargo manifests.** Dependency arrows: check `[dependencies]` in each
   crate's `Cargo.toml`; the report lists what you verified.
4. **Goldens untouched.** `./scripts/check.sh` green, goldens byte-identical.
5. **Docs build:** `cd docs && npm run build` succeeds.
6. **Commit:** conventional prefix, English message, bean id in the body. No push.

## Acceptance (measurable)

- `docs/content/ARCHITECTURE.md` exists, Guide/order 1, and the Guide order values are 0..5 with no
  duplicate.
- Every `crates/…` path mentioned in the page exists (`for p in ...; do test -e $p; done` — list in
  the report).
- The crate dependency arrows match the manifests: report lists, per crate, the `[dependencies]` it
  saw.
- `cd docs && npm run build` → success (exit 0), and `./scripts/check.sh` → green.
- Report names any place where the real pipeline differed from this spec's assumption.

## Boundary

This is a documentation lane: no behaviour changes, no refactors, no new tests. If you find a real
architectural defect while mapping, write it in the report as a finding — do not fix it here.
