# Lane css-media-ulv4 — compile media-query keys in `css` (ulv4)

You work in `/home/agents/workspace/projects/mitosis-rs-wt/css-media-ulv4`, branch
`feat/css-media-ulv4`, based on `main` of `mitosis-rs` (a Rust port of the JavaScript
Mitosis compiler). Do not switch branches, do not push, do not merge into main. You may
run `git merge main` inside your branch before reporting, as described below.

## Bean and acceptance criteria

Bean `mitosis-rs-ulv4` (read the full body with `beans show mitosis-rs-ulv4`):

> compile media-query keys in `css` (partial -> supported)
>
> A `css={{ '@media (max-width: 500px)': {...} }}` block is not compiled: React leaves
> the raw key in its `style` object and CSS targets emit mangled rules such as
> `media-max-width: 500px)': {`.
>
> Acceptance:
> - Fixture with a media query produces valid CSS/JS per target (checked by eye and by
>   the golden comparison where a golden exists).
> - `docs/content/JSX-LITE.md` row `css` moves from *partial* to *supported* (or names
>   the one target that still cannot).
> - `scripts/check.sh` green.

The coordinator updates the `docs/content/JSX-LITE.md` row after the merge, not this
lane. In your report name any target that still cannot express the media query, so the
coordinator can word the row accurately.

## Allowed files

Only touch these files:

- `crates/core/src/codegen/*.rs` — **only the style emission for the `css` prop**
  (media-query keys in style objects). Do not change hook, conditional/`Show`, `For`,
  context, ref or `useTarget` emission; other lanes are working on those functions.
- `testdata/challenges/*.lite.tsx` — a new fixture for the media-query `css` case (the
  challenge corpus has no stored golden).
- Unit tests inside the allowed `crates/core/src/codegen/*.rs` files.

Do **not** touch `crates/core/src/builder/mod.rs`, `crates/core/src/ir.rs` (if you
believe the IR needs a change, stop and ask the coordinator), `docs/content/JSX-LITE.md`,
`docs/src/**`, `docs/astro.config.mjs`, `.beans/**`, `scripts/check.sh`.

## Rules

1. **Read with lean-ctx, not with raw shell.** `ctx_read` for files (never `cat`/`sed -n`),
   `ctx_grep`/`ctx_find` for searches (never `grep -rn`/`find` over the tree), `ctx_shell` for
   build and test output so only the summary enters your context, `ctx_diff` for large diffs.
   Raw `grep` only when ctx cannot answer the question, and then with a bounded pattern.
   A lane without this sentence reads raw: measured 30–68 shell reads per lane against
   0–6 ctx calls.
2. **Existing goldens must stay byte-identical.** `python3 scripts/compare.py` compares
   against recorded goldens under `testdata/golden/`. Do not regenerate or edit any
   existing golden. **If a golden changes, stop and report why instead of regenerating
   it.**
3. **Gate before you report:** `./scripts/check.sh` must be green (build, tests, clippy
   `-D warnings`, goldens, no machine-local paths). Paste the step results in your
   report.
4. **Commit** in English with conventional prefix (`feat(core):`) and mention the bean
   id `mitosis-rs-ulv4` in the message. Do not push.
5. **Before you report**, run `git merge main` inside your branch so integration state
   is visible. If that merge has conflicts, do not drop either side's work: stop and
   report the conflicted files so the coordinator resolves them.

## Report

When the gate is green, call `horch done`. The body must be one short paragraph,
**without backticks, `$()` or quotes** (the shell of your pane evaluates it): what
changed, which targets emit the media query, any target left unsupported with a named
reason, and the check.sh numbers. Then stop — do not start work that is not in this
spec.
