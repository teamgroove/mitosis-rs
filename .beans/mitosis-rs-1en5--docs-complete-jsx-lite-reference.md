---
# mitosis-rs-1en5
title: 'docs: complete JSX Lite reference'
status: todo
type: task
priority: high
tags:
    - docs
    - jsx-lite
created_at: 2026-12-25T19:40:02Z
updated_at: 2026-12-25T19:40:02Z
---

Repo: a mitosis-rs worktree (branch `feature/jsx-lite-docs`).
The docs live as markdown in `docs/*.md`; the Astro site in `site/` renders them (content collection
points at `docs/` through a symlink). Every page needs frontmatter: `title`, `description`,
`group` (`Guide` or `Reference`), `order`.

YOUR TASK: write the missing, **comprehensive** documentation of JSX Lite — the `.lite.tsx` source
language — as `docs/JSX-LITE.md`.

SOURCE MATERIAL (read these; do not invent syntax)
- https://mitosis.builder.io/docs/components/ — components, state (`useStore`, `useState`, methods,
  getters), styling (`css` prop, media queries at the top level of the object, `import 'x.css'`,
  headless/class-based), `class` vs `className`, control flow (`<Show>`, `<For>`), `props.children`,
  `<Fragment>`, named slots (`<Slot name>`), default slot content.
- https://mitosis.builder.io/docs/hooks/ — `useRef`, `forwardRef` for React, `useStyle`, `onInit`,
  `onMount`, `onUnMount`, `onUpdate` (with and without dependency array), `useDefaultProps`,
  `useTarget`.
- https://mitosis.builder.io/docs/context/ — `*.context.lite.ts` files, `createContext`,
  `useContext`, `setContext`, `<Context.Provider>`.
- https://mitosis.builder.io/docs/gotchas/ — the known limitations (state shadowing, async methods
  on state, props in initial state, computed state, destructuring from state, default props via
  destructuring, `...rest`).
- The original repository: https://github.com/BuilderIO/mitosis (source of truth if the docs are
  ambiguous).

STRUCTURE (about 400–600 lines, English, headings h2/h3)
1. What JSX Lite is: a static subset of JSX, compiled to a JSON IR, then serialised per target.
   Show the tiny component → IR → React/Angular idea briefly.
2. Anatomy of a component: one default export per file, `.lite.tsx`, plain function returning JSX.
3. State: `useStore` (the name must be `state`), `useState`, methods, getters, and the rule that
   initial values must be JSON-serialisable.
4. Props: reading, `props.children`, default props (`useDefaultProps`), and why destructuring is not
   supported.
5. Control flow: `<Show when else>`, `<For each>` with item and index, `<Fragment key>`, `<Slot>`,
   default slot content.
6. Styling: the `css` prop (camelCase keys, media queries as keys), `useStyle`, imported CSS files,
   headless components with `class`, `class` vs `className`.
7. Lifecycle: `onInit`, `onMount`, `onUpdate` (with/without deps), `onUnMount`, `useRef`.
8. Context: the `.context.lite.ts` file convention, `createContext`, `useContext`, `setContext`,
   `<Context.Provider>`.
9. Target-specific code: `useTarget`.
10. Gotchas and limitations — one subsection per limitation, each with "what fails" and "what to do
    instead", mirroring the original page.
11. **What mitosis-rs supports today.** This is the section that matters and that you must *verify
    against this repository*, not against the Builder docs:
    - grep `crates/core/src` for each feature (`useStore`, `useState`, `useRef`, `useStyle`,
      `onInit`, `onMount`, `onUnMount`, `onUpdate`, `useDefaultProps`, `useTarget`, `useMetadata`,
      `createContext`, `useContext`, `setContext`, `Show`, `For`, `Slot`, `Fragment`, `css`,
      `class`/`className`) and record for each: supported, partially supported (say what is missing),
      or not supported.
    - Check `docs/ADAPTER-TESTS.md`, `docs/COMPAT.md` and `testdata/components/*.lite.tsx` for
      evidence, and the gate (`scripts/gate.sh`, 90/90 compat parity) as the claim of behavioural
      parity with the original.
    - Be honest. A feature that the parser ignores but never errors on is "accepted but dropped" —
      say that, it is the most dangerous kind. Do not claim support you cannot point at in the code.
12. A short "Where to read the original" block linking the four Builder docs pages and the repo.

RULES
- Every code sample is a real `.lite.tsx` snippet; no pseudo-code, no invented hook names.
- Use the site's existing markdown style: `##` sections, fenced ```tsx blocks, tables where they help.
- Frontmatter: `title: "JSX Lite"`, a one-sentence `description`, `group: Guide`, **`order: 0`** so it
  sorts before "Build & Packaging" (order 1) without touching the other pages.
- Do not touch anything outside `docs/JSX-LITE.md`. No changes to `site/`, `crates/`, adapters or
  workflows.
- Do not merge into `main`. Commit in English, `git push -u github HEAD`.

VERIFY
- `cd site && npm run build` → clean, and the page appears in the built nav:
  `grep -o 'href="/docs/jsx-lite"' site/dist/index.html` (or `/docs/build/`) must find a link.
- Render check: serve `site/dist` (`python3 -m http.server`) and open `/docs/jsx-lite/` with
  `agent-browser` (`agent-browser open`, then `agent-browser get text h1`). Confirm the h1 and that
  the code blocks are highlighted.

ANSWER ONLY WITH (no prose):
file: docs/JSX-LITE.md
lines: <n>
sections: <n h2>
features-supported: <n>
features-partial: <n>
features-missing: <n>
site-build: <clean|errors>
page-renders: <yes|no>
head: <git rev-parse --short HEAD>
