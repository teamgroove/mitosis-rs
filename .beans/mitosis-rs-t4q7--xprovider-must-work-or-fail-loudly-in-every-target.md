---
# mitosis-rs-t4q7
title: '`<X.Provider>` must work or fail loudly in every target'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T15:24:21Z
updated_at: 2026-12-27T15:25:28Z
parent: mitosis-rs-lnon
---

`<X.Provider value={...}>` reaches the builder as an ordinary element whose tag is a member
expression. Five of the twenty-two codegens recognise it by inspecting that tag
(`react`, `react_native`, `qwik`, `solid`, `swift`); the other seventeen emit it as a literal
`<X.Provider>` tag, which is not a construct in Vue, Svelte, Angular, Lit, Stencil, Alpine,
Marko or the template targets. A component that provides context therefore breaks outside the
React family, and nothing says so.

## Scope

For every target, one of three outcomes — silence is not one of them:

1. **A working equivalent**, where the target has a context concept: Vue `provide`/`inject` in a
   wrapper script block, Svelte `setContext` in a wrapper component, Angular `providers` on a
   generated wrapper, Lit `@provide`/`@consume` where the target library supports it.
2. **A clear compile error** naming the target, e.g. `context provider is not portable to
   alpine; setContext is`, instead of emitted HTML that cannot work.
3. **A supported passthrough**, where the target consumes the same JSX (React Native, Qwik,
   Solid, React, Swift already do).

## Acceptance

- A fixture `context-provider-basic` with a provider and a consumer compiles for every target
  that claims support, and fails loudly with the target named for every target that does not.
- `docs/content/JSX-LITE.md` compatibility section loses the `Context.Provider` limit and
  instead names which targets carry it.
- Gate green, goldens untouched.
