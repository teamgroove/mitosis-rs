# AGENTS.md — how to work in this repository

Read this before touching anything. It is loaded automatically for every agent session in this
repo, so nothing here has to be repeated in a lane spec.

## Read with the ctx tools, not with the shell

`lean-ctx` is registered as an MCP server (`ctx_read`, `ctx_grep`, `ctx_find`, `ctx_shell`,
`ctx_diff`, `ctx_metrics`) and `codegraph` is registered too. Both are available in every
session. Using them is a decision, not a default: an agent that is not told will reach for
`shell` and read the tree raw.

- Files: `ctx_read`. Not `cat`, `head`, `sed -n`.
- Searches: `ctx_grep` / `ctx_find`. Not `grep -rn` / `find` over the tree.
- Builds and tests: `ctx_shell`, so only the summary enters the context.
- Large diffs: `ctx_diff`.
- Structural questions ("who calls this", "where does this type flow"): `codegraph`, before
  grepping.
- Raw `grep` only when ctx cannot answer, and then with a bounded pattern and a `timeout`.

Measured on 2026-12-27: one lane without this rule made 109 raw shell calls and zero ctx calls;
two sibling lanes with it made 43 and 35 ctx calls out of 44 and 53 tool calls.

If `ctx_*` is missing in a session, that is a broken lane — report it instead of reading raw.

## Before you claim anything

- Gate: `./scripts/check.sh` (build, tests, clippy `-D warnings`, golden comparison). Green
  means those four steps passed, nothing else.
- Recorded goldens stay byte-identical. A changed golden is a finding to report, never a file
  to regenerate.
- Numbers in prose come from a command you ran in this session. No estimates presented as
  measurements.

## Working rules

- The `.beans/` board belongs to the coordinator. Agents do not change bean files, status or
  titles.
- Commit messages in English, conventional prefix, bean id in the body. Do not push.
- Documentation moves with the code: a feature that changes behaviour updates
  `docs/content/*.md` in the same commit, including any count it makes wrong.
- One lane one file set. If the work needs a file outside your spec's list, ask — do not widen
  the scope yourself.
