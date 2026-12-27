# Lane gaps-a — close the four smallest JSX-Lite gaps

You work in `/home/agents/workspace/projects/mitosis-rs-wt/gaps-a`, branch
`feat/jsxlite-gaps-a`, based on `main` of `mitosis-rs` (a Rust port of the JavaScript
Mitosis compiler). Do not switch branches, do not push, do not merge.

## Why

`docs/content/JSX-LITE.md` section 11 lists what the compiler really supports, written
from the code on 2026-12-26: 7 supported, 7 partial, 6 missing of 20 features. The
missing ones are accepted by the parser and then silently dropped, which is the
dangerous case: the output compiles and the feature never happened.

Four of them are small. Close them in this lane. Beans carrying the acceptance criteria:

| bean | feature |
|---|---|
| `mitosis-rs-jccy` | `onInit` — treat like `onMount` |
| `mitosis-rs-8r7i` | `useMetadata` — fill the IR `meta` map |
| `mitosis-rs-y1fk` | `<Show else={...}>` — fill `meta.else` |
| `mitosis-rs-kqlh` | `<For key={...}>` — key instead of skipping it |

Read each bean body before starting: `beans show <id>`.

## Where the code is

- Parser/builder: `crates/core/src/builder/mod.rs` (`collect_hooks` ~612-693,
  `build_conditional_show`, `build_for_children` ~883-934, `collect_*` fns).
- IR: `crates/core/src/ir.rs`.
- Targets: `crates/core/src/codegen/*.rs` (react, vue, svelte, solid, angular, html, …).
- Fixtures: `testdata/components/*.lite.tsx`, semantic traps in `testdata/challenges/`
  driven by `scripts/challenges.py`; recorded parity in `scripts/compare.py`.

## Rules

1. **Read with lean-ctx, not with raw shell.** `ctx_read` for files (never `cat`/`sed -n`),
   `ctx_grep`/`ctx_find` for searches (never `grep -rn`/`find` over the tree), `ctx_shell` for
   build and test output so only the summary enters your context, `ctx_diff` for large diffs.
   Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
   A lane without this sentence reads raw: measured 30–68 shell reads per lane against
   0–6 ctx calls.
2. **Only these files** (plus new fixtures and their registration):
   `crates/core/src/builder/mod.rs`, `crates/core/src/ir.rs`,
   `crates/core/src/codegen/*.rs`, `testdata/components/*.lite.tsx`,
   `testdata/challenges/*`, `docs/content/JSX-LITE.md`.
   Do **not** touch `docs/src/**`, `docs/astro.config.mjs`, `.beans/**`, `scripts/check.sh`.
3. **Byte parity must survive.** `python3 scripts/compare.py` compares against recorded
   goldens. Existing goldens must stay byte-identical — the four features only emit
   something when a component uses them, and no existing fixture does. If a golden
   changes, stop and report why instead of regenerating it.
4. **Gate before you report:** `./scripts/check.sh` must be green (build, tests, clippy
   `-D warnings`, goldens). Paste the four step results in your report.
5. **Update the doc with the code, not with hope.** For every bean you close, flip its row
   in `docs/content/JSX-LITE.md` from missing/partial to supported, keep the evidence
   column pointing at the code (function + line), and recompute the sentence
   `Counts: **7 supported**, **7 partial**, **6 missing** (20 features).`
6. **Commit** in English, one commit per feature, conventional prefix (`feat(core):`),
   and mention the bean id in the message. Do not push.
7. **Do not invent fixtures to make a claim true.** If a form cannot be supported without
   touching a target you are not allowed to touch, say so in the report and leave the row
   at partial with a named reason.

## Report

When the gate is green, call `horch done`. The body must be one short paragraph, **without
backticks, `$()` or quotes** (the shell of your pane evaluates it): which beans you closed,
the check.sh numbers, and anything you deliberately left open. Then stop — do not start
work that is not in this spec.