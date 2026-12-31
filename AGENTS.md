# AGENTS.md — how to work in this repository

Read this before touching anything. It is loaded automatically for every agent session in this
repo, so nothing here has to be repeated in a lane spec.

## Read with the ctx tools, not with the shell

`lean-ctx` and `codegraph` are registered as MCP servers in `~/.config/opencode/opencode.json`.
In opencode they are **not** top-level tools — you reach them through the `execute` tool, with the
server name as the key. These are the real call shapes, checked against both servers on
2026-12-31 (lean-ctx exposes 47 tools; codegraph exposes four — `codegraph_search`,
`codegraph_callers`, `codegraph_node`, `codegraph_explore`). Codegraph runs as ONE shared HTTP
server (`codegraph-http.service`, `http://127.0.0.1:8111/mcp`) used by opencode, Pi, Codex and
Hermes alike, so **every codegraph call must carry `projectPath`** with the absolute repo path.
Without it the tool answers "No indexed project resolved" and the call is wasted:

```js
// one file, absolute path
await tools["lean-ctx"].ctx_read({ path: "/abs/repo/crates/core/src/ir.rs" });
// several at once
await tools["lean-ctx"].ctx_multi_read({ paths: ["/abs/a.rs", "/abs/b.rs"] });
// search the tree — there is no ctx_grep and no ctx_find
await tools["lean-ctx"].ctx_search({ pattern: "useMetadata", path: "/abs/repo" });
// build / gate: summary instead of 500 lines
await tools["lean-ctx"].ctx_shell({ command: "./scripts/check.sh", cwd: "/abs/repo" });
// structure instead of grep
await tools["lean-ctx"].ctx_outline({ path: "/abs/repo/crates/core/src/builder/mod.rs" });
await tools["lean-ctx"].ctx_callers({ symbol: "collect_hooks", file: "/abs/repo/crates/core/src/builder/mod.rs" });
// symbol lookup (cheapest) — name to file:line, no source
await tools["codegraph"].codegraph_search({ query: "collect_hooks", projectPath: "/abs/repo" });
// callers / callees of one symbol
await tools["codegraph"].codegraph_callers({ symbol: "collect_hooks", projectPath: "/abs/repo" });
// one file with Read's shape, plus which files depend on it
await tools["codegraph"].codegraph_node({ file: "crates/core/src/builder/mod.rs", projectPath: "/abs/repo" });
// repo-wide question: source of the relevant symbols grouped by file
await tools["codegraph"].codegraph_explore({ query: "where is meta read in codegen", projectPath: "/abs/repo" });
```

Everything else in lean-ctx follows the same shape: `ctx_symbol`, `ctx_callees`, `ctx_impact`,
`ctx_tree`, `ctx_delta`, `ctx_edit`, `ctx_metrics`.

- Files: `ctx_read` / `ctx_multi_read`. Not `cat`, `head`, `sed -n`.
- Searches: `ctx_search`. Not `grep -rn` / `find` over the tree.
- Builds and tests: `ctx_shell`, so only the summary enters the context.
- Structural questions ("who calls this", "where does this type flow"): `ctx_callers`,
  `ctx_impact`, then `codegraph_explore`, then grep.
- No codegraph tool works without an index, and the index is **per directory**: the main checkout
  and every lane worktree each have their own `.codegraph/`. The main repo was rebuilt on
  2026-12-31 with codegraph-rust 0.59.0 (296 files, 4,702 nodes, 12,287 edges, 3.0 s). Indexes
  written by the old TypeScript codegraph (≤1.6.0) are **unreadable** by 0.59.0 — "index database
  has no state slots" — and have to be rebuilt, not just re-synced. A new lane worktree runs
  `codegraph init` once before its first structural question. `.codegraph/` ignores itself through
  its own `.gitignore` (`*`), so `git status` stays clean and a lane teardown needs no commit.
- A query like *"who calls collect_hooks and where is the IR meta map written"* returns the blast
  radius with caller counts plus the verbatim numbered source — cheaper and more complete than
  three `ctx_search` calls. After edits or a merge that touched `crates/`, run `codegraph sync`;
  a stale index answers with stale callers.
- If the answer is *"no .codegraph found"*, the `projectPath` was a directory that was never
  indexed. Use the lane's own worktree path (or the main repo for untouched files) and report it
  rather than falling back to grep for the rest of the run.
- Three doc samples are knowingly unparseable and contribute nothing to the graph:
  `docs/content/targets/{alpine,liquid,svelte}/tag-list.lite.tsx` hold rendered template output
  (Alpine, Liquid and Svelte markup), not TSX. `codegraph init` warns about them on every rebuild;
  that is expected, not a defect to chase.
- Raw `grep` only when ctx cannot answer, and then with a bounded pattern and a `timeout`.

Measured on 2026-12-27: one lane without this rule made 109 raw shell calls and zero ctx calls;
two sibling lanes with it made 43 and 35 ctx calls out of 44 and 53 tool calls.

If `ctx_*` is missing in a session, that is a broken lane — report it instead of reading raw.

## Reviews are files, not reasoning

A merge needs a review, and a review needs an artifact: `reviews/<bean-id>-<lane>.md`, format in
`reviews/README.md`. Written by a **fresh agent** with read-only intent — not by the author, not by
the coordinator that merges. The reviewer runs the gate itself and records the four numbers; a
verdict without that table is not a verdict. Findings become beans before the merge.

A review that lives in the coordinator's own thinking is invisible to everyone and gone at the
next turn: nobody can check afterwards what was actually verified, and no one can read it weeks
later.

## Before you claim anything

- Gate: `./scripts/check.sh` (build, tests, clippy `-D warnings`, golden comparison). Green
  means those four steps passed, nothing else.
- Recorded goldens stay byte-identical. A changed golden is a finding to report, never a file
  to regenerate.
- Numbers in prose come from a command you ran in this session. No estimates presented as
  measurements.

## Working rules

- The bean board CLI is `beans`, and `codegraph` is available too — both are symlinked into
  `/usr/local/bin`, so they resolve in every lane shell. If one really is missing, say so instead
  of substituting a raw `git`/`grep` workaround. The board belongs to the coordinator; agents do
  not change bean files, status or titles.
- Commit messages in English, conventional prefix, bean id in the body. Do not push.
- Documentation moves with the code: a feature that changes behaviour updates
  `docs/content/*.md` in the same commit, including any count it makes wrong.
- One lane one file set. If the work needs a file outside your spec's list, ask — do not widen
  the scope yourself.
