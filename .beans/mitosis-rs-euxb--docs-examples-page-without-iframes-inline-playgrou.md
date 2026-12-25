---
# mitosis-rs-euxb
title: 'docs: examples page without iframes - inline playground and real islands'
status: todo
type: task
priority: high
tags:
    - docs
    - examples
created_at: 2026-12-25T20:17:03Z
updated_at: 2026-12-25T20:17:03Z
---

Repo: a mitosis-rs worktree (branch `feature/examples-inline`).
`site/` is the docs site (Astro 5, static, femto CSS). It currently has `/examples` with **two
iframes**: `/playground/` (the compiler running in the browser) and the deployed islands demo.

RENÉ'S ORDER: both iframes go away. Both must become **real parts of the page** — no `<iframe>`
anywhere on `/examples`.

1. PLAYGROUND INLINE
   - Move the playground from its own static bundle into the page: take the markup and the logic from
     `/home/agents/workspace/projects/mitosis-astro-demo/src/components/CompilerPlayground.astro`
     (vanilla, no framework) and make it `site/src/components/Playground.astro`.
   - It still loads the jco-transpiled component from `site/public/playground/compiler/` (that build
     step stays: `site/scripts/sync-playground.mjs`, wired as `prebuild`/`predev`). Import map and all
     asset paths must point at `/playground/compiler/…`, not at a nested document.
   - Typing in the editor compiles in the browser for all five targets and updates the output panes —
     that behaviour is the whole point, keep it.
   - Style it with the site's own CSS (femto tokens), not by copying the demo's stylesheet wholesale.
     It has to look like it belongs to the docs page.

2. REAL ISLANDS
   - One `.lite.tsx` source, four hydrated islands (React, Svelte, Vue, Solid), rendered directly in
     the page with `client:load` — like the demo, but inside the docs site.
   - Add the integrations to `site/package.json` and `site/astro.config.mjs`
     (`@astrojs/react`, `@astrojs/svelte`, `@astrojs/vue`, `@astrojs/solid-js`). They are dev/build
     dependencies of the docs site now; that is the price of the order.
   - Generate the four target files at build time, not by hand:
     `site/scripts/generate-islands.mjs` runs the mitosis-rs CLI
     (`cargo build -q -p mitosis-rs-cli` then `target/debug/mitosis-rs -t <target> <file>`) on a copied
     source `site/src/islands/counter.lite.tsx` and writes
     `site/src/generated/{react,svelte,vue,solid}/`. Wire it as `prebuild`/`predev`, print what it
     generated. `site/src/generated/` stays out of git (`.gitignore`).
   - If the CLI cannot be built (no cargo), the script must fail loudly with the exact command that
     failed — the docs build may not silently ship without the islands.

PAGE
- Keep the existing structure and text of `/examples`, replace the two iframe blocks with the inline
  playground and the islands section.
- The islands section explains in two sentences what is being proved (one source → four frameworks,
  hydrated), and the playground section what it proves (the component runs in the browser).
- Mobile: the playground stacks (source above outputs), the islands stack; no horizontal overflow at
  420 px.

VERIFY — all of it, with real measurements
- `cd site && npm run build` → clean; `grep -c "<iframe" site/dist/examples/index.html` → **0**.
- Serve `site/dist` and use `agent-browser` on `/examples/`:
  - playground: type into `#pg-source`, dispatch input, read `.out__code` — the output must change;
  - islands: click the counter button in the React island and read the displayed number — it must
    increase (that is the hydration proof); do the same for at least one more framework;
  - `document.documentElement.scrollWidth <= window.innerWidth` at 1440 and at 420.
- Report the built sizes of the generated chunks so the cost of the four integrations is on record.

RULES
- Only `site/**`. Do not touch `docs/`, `crates/`, adapters, workflows or the demo project.
- No `<iframe>` on `/examples`. If something truly cannot work without one, stop and say which part and why.
- Do not merge into `main`. Commit in English, `git push -u github HEAD`.

ANSWER ONLY WITH (no prose):
iframes-on-page: <n>
playground-inline-compiles: <yes|no>
islands: <n>/4 hydrated
islands-click-proof: <framework: before→after>
overflow-420: <none|yes>
bundle-cost: <MiB per framework>
build: <clean|errors>
head: <git rev-parse --short HEAD>
