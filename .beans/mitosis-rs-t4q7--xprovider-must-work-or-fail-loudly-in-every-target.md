---
# mitosis-rs-t4q7
title: '`<X.Provider>` must work or fail loudly in every target'
status: completed
type: task
priority: normal
created_at: 2026-12-27T15:24:21Z
updated_at: 2026-12-27T15:51:40Z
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

## Summary of Changes

Closed in lane provider-portable-t4q7 (merged into main as 78bd3a2; final review verdict pass in reviews/t4q7-provider-portable-t4q7.md; gate 227 tests pass, clippy 0 warnings, 36/36 goldens identical). Context.Provider has explicit outcome for every real target (21; 22 codegen files incl mod.rs/css.rs): passthrough react/reactNative/preact/rsc/taro/solid/mitosis (mitosis carries consumer useContext), translated svelte setContext/getContext, vue provide/inject, qwik useContextProvider/useStore (all with props declared modern+compat), clear target-named errors for html/angular/stencil/lit/alpine/liquid/marko/template/swift/webcomponent/customElement; misuse (outside root/multiple/missing value) rejected; fixture context-provider-basic and 21-target tests added; goldens untouched. Coordinator refreshed bundled wasm on main after merge.
