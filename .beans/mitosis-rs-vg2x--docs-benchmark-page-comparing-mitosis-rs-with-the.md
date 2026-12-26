---
# mitosis-rs-vg2x
title: 'docs: benchmark page comparing mitosis-rs with the original Mitosis CLI'
status: todo
type: task
priority: high
tags:
    - docs
    - benchmark
created_at: 2026-12-26T14:21:43Z
updated_at: 2026-12-26T14:21:43Z
---

Repo: a mitosis-rs worktree (branch `feature/benchmark-docs`).
Task: a **benchmark page in the docs** that compares `mitosis-rs` with its predecessor, the original Mitosis
CLI (JavaScript, `@builder.io/mitosis-cli`), measured on this machine.

THE ORIGINAL CLI IS ALREADY INSTALLED (do not npm-install anything):
`/home/agents/workspace/projects/mitosis-wasm/node_modules/.bin/mitosis`
Usage: `mitosis compile -t <target> <file.lite.tsx>`
Ours: `cargo build --release -p mitosis-rs-cli` → `target/release/mitosis-rs -t <target> <file.lite.tsx>`

A PROBE ALREADY RAN, treat it as a hypothesis to confirm, not as a result to copy:
one component (`testdata/components/counter.lite.tsx`), target `react`, 5 warm runs each:
ours ≈ 2.1 ms median (first run 12 ms), original ≈ 1360 ms median (1354–1728 ms).

WHAT TO DELIVER

1. `scripts/bench-compare.py` (Python 3, stdlib only) that measures both CLIs and prints a table plus
   writes JSON. It must:
   - take medians over at least 15 warm runs per case (one untimed warm-up run first),
   - cover all components in `testdata/components/*.lite.tsx` × the targets `react`, `svelte`, `vue`,
     `html`, `solid` (adjust if a component cannot compile for a target — report that, do not skip silently),
   - measure per invocation: wall time (ms) and **peak RSS of the child** (`resource.getrusage(RUSAGE_CHILDREN)`
     delta, or `/proc/<pid>/status` VmHWM sampled after exit — say which method you used),
   - report a separate "startup only" number for both sides (e.g. a run on a trivially small input, or
     `mitosis --version` vs `mitosis-rs --version`), because the gap is dominated by runtime startup and
     the page must say so,
   - print install size: our release binary size, and `du -sh` of the original's `node_modules` tree it needs,
   - be re-runnable on any machine and note the host (`nproc`, CPU model, RAM) at the top of its output.

2. `docs/BENCHMARK.md` (frontmatter: `title: "Benchmark"`, one-sentence `description`,
   `group: Reference`, `order: 3`) with:
   - **What is measured, and what is not.** Two compilers that produce the same output for the same
     input: the original JS CLI and this Rust port. Say clearly that a large part of the difference is
     process startup (Node + its toolchain vs a 4 MB static binary), not parsing or code generation,
     and give the startup-only numbers that prove it.
   - The measured table(s): per-case medians, the batch total for the whole corpus, peak RSS, install size.
   - **Honest caveats:** one machine, one corpus of small components, warm filesystem cache, medians not
     means, and that a huge single component would shift the ratio toward the compilers themselves.
   - **Parity is not part of this benchmark**: correctness is claimed by `scripts/gate.sh` (90/90,
     byte-identical in `--compat`), and the page must link to that instead of implying speed == quality.
   - A "reproduce it" section with the exact commands.
   - No numbers that the script did not produce. If a measurement is impossible, write why.

3. Add the page to the docs navigation automatically (it is a normal content-collection page, so it
   appears by itself) — check that it shows up, don't edit the nav by hand.

RULES
- Only `docs/BENCHMARK.md`, `scripts/bench-compare.py`, and if needed `testdata/` inputs. Nothing in
  `site/`, `crates/`, adapters or workflows.
- Do not change the compilers to make a number look better. If `--compat` is needed for a fair
  comparison (the original has its own quirks), measure and state which mode each side ran in.
- Do not merge into `main`. Commit in English, `git push -u github HEAD`.

VERIFY
- `python3 scripts/bench-compare.py --quiet` runs end to end and prints its table.
- `cd site && npm run build` is clean and `/docs/benchmark` exists in `dist`.
- `agent-browser open <local dist>/docs/benchmark/` renders; report the h1 and the number of tables.

ANSWER ONLY WITH (no prose):
page: docs/BENCHMARK.md
script: scripts/bench-compare.py
ours-median-ms: <n>
orig-median-ms: <n>
startup-ours-ms: <n>
startup-orig-ms: <n>
rss-ours-mb: <n>
rss-orig-mb: <n>
corpus: <components x targets>
host: <cpu, cores, ram>
site-build: <clean|errors>
head: <git rev-parse --short HEAD>
