---
# mitosis-rs-0c46
title: docs site on femto instead of the custom design system
status: todo
type: task
priority: high
tags:
    - docs
    - femto
created_at: 2026-12-25T18:34:39Z
updated_at: 2026-12-25T18:34:39Z
---

Repo: a mitosis-rs worktree (branch `feature/femto-docs`).
The docs site lives in `site/` (Astro 5, static). Today its whole design is one hand-written
`site/src/styles/global.css` with a custom token set (--bg, --fg, --accent, …), a custom header,
sidebar and TOC.

YOUR TASK: rebuild the site on **femto** (https://femto.style) instead of that custom design system.
The content, the search and the interactive behaviour stay; the styling becomes femto's.

WHAT FEMTO IS (read https://femto.style/docs before writing code — do not invent an API)
- Classless CSS, built on Pico. One file `dist/femto.min.css`, no JavaScript, semantic HTML.
- Load order in `<head>`: femto → theme file → option files → your own stylesheet.
- Install it locally, do not use the CDN: `npm install @leoherzog/femto`, then import by path, e.g.
  `import '@leoherzog/femto/dist/femto.min.css'` and, for a theme, `@leoherzog/femto/css/themes/orange.css`
  (azure is built in; the other 19 are files). One option to load: `css/options/responsive-spacings.css`.
- Schemes: femto picks light/dark from `prefers-color-scheme` via `light-dark()`; `data-theme="light"|"dark"`
  on `<html>` (or an element) overrides it. Your theme toggle must therefore set
  `document.documentElement.dataset.theme` — the current implementation already does something similar;
  keep the localStorage persistence and the pre-paint inline script.
- Customisation happens through `--femto-*` custom properties (`--femto-primary`, `--femto-spacing`,
  `--femto-typography-spacing-vertical`, `--femto-border-radius`, …), not by overriding element rules.
- `main.container` is femto's page container; `<article>` is the card; `<details>`/`<summary>` the
  accordion; tables, forms and buttons are styled from their elements.

PICK THE THEME: `orange` (the site's accent is a burnt orange; if the rendered result looks wrong in
light *and* dark, `pumpkin` is the fallback — say which you used).

WHAT MUST SURVIVE (this is a conversion, not a redesign of the product)
- Astro content collections and the symlink `src/content/docs -> ../../docs` (do not touch `docs/`).
- Build-time search index (`/search-index`) and the dialog with `/` and `Ctrl/Cmd+K`.
- TOC with scrollspy, copy buttons on code blocks, heading anchors, mobile nav toggle.
- The `/targets` page with all 21 highlighted outputs.
- The hex wall (`src/components/HexWall.astro`) — it stays, but recolour it from `--femto-*` tokens
  instead of the old `--c`/`--bg-elev` set.
- `astro.config.mjs`: `site`, trailingSlash, shiki dual themes.

WHAT GOES
- The custom design system in `global.css`: replace it with femto's imports plus a small `site.css`
  that only contains what a classless framework cannot know — the three-column docs shell
  (sidebar / article / TOC), the search dialog, the hex wall and the code-block label/copy affordances.
  No second token system: use `--femto-*` and, if you truly need a value femto has no token for,
  a `--site-*` variable, documented in one comment block.
- The hero's hand-built gradient/terminal chrome if femto's own elements do it better; a plain
  `<header>`, `<hgroup>`, `<p>` and a `<pre><code>` block are acceptable if they look right.

TRAP FROM THE DOCS — read it, it will bite otherwise
Vite/Lightning CSS rewrites `light-dark()` for older browser targets, which makes `data-theme` stop
working. After the build, check the emitted CSS still contains `light-dark(`:
`grep -c 'light-dark(' site/dist/_astro/*.css`. If it is 0, set the targets in `astro.config.mjs`
(`vite.build.cssTarget` and, if Lightning CSS is active, `vite.css.lightningcss.targets`) to femto's
minimum versions: chrome125, edge125, firefox128, safari17.5, ios17.5.

VERIFY (all of it, with real output)
- `cd site && npm install && npm run build` → no errors.
- `grep -c 'light-dark(' site/dist/_astro/*.css` → greater than 0.
- Serve `site/dist` on 127.0.0.1:4399 (`python3 -m http.server`) and screenshot with the Playwright
  Chrome: `~/.cache/ms-playwright/chromium-*/chrome-linux64/chrome --headless=new --no-sandbox
  --disable-gpu --hide-scrollbars --window-size=1440,1200 --virtual-time-budget=5000 --screenshot=…`
  — landing, `/docs/build`, `/targets`, and one at 420 px wide. Look at them; a build that compiles
  is not a page that works.
- Check the toggle: with `data-theme="dark"` on `<html>` the page must switch, i.e. the emitted CSS
  really carries both schemes.

RULES
- Only `site/**`. Do not touch `docs/`, `crates/`, adapters or workflows.
- No CDN links and no external fonts.
- Do not merge into `main`. Commit in English, `git push -u github HEAD`.

ANSWER ONLY WITH (no prose):
femto-version: <from package.json>
theme: <orange|pumpkin>
site-css-lines: <n>
light-dark-in-dist: <n>
pages-ok: <3/3>
screenshots: <paths>
head: <git rev-parse --short HEAD>
