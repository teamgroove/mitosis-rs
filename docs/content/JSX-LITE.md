---
title: "JSX Lite"
description: "The .lite.tsx source language: components, state, props, control flow, styling, lifecycle, context, and what mitosis-rs supports today."
group: Guide
order: 0
---
# JSX Lite

## 1. What JSX Lite is

JSX Lite is the component source language Mitosis compiles: a **static subset of JSX/TSX**.
A `.lite.tsx` file is parsed into Mitosis' JSON intermediate representation (IR, with
`@type: "@builder.io/mitosis/component"`), and each target generator serialises that IR
into React, Vue, Svelte, Angular, Solid, Lit, HTML and the other targets. It looks like
React, but is deliberately prescriptive: state comes from `useStore` or `useState`,
control flow uses `<Show>` and `<For>`, and logic must be representable in the IR. There
is no arbitrary JSX expression escaping to the target.

```tsx
import { useState } from '@builder.io/mitosis';

export default function Greeting(props) {
  const [count, setCount] = useState(0);
  return (
    <button onClick={() => setCount(count + 1)}>
      Hello {props.name}: {count}
    </button>
  );
}
```

The IR records state and the JSX tree with bindings (abbreviated):

```json
{
  "@type": "@builder.io/mitosis/component",
  "name": "Greeting",
  "state": { "count": { "code": "0", "propertyType": "normal", "type": "property" } },
  "children": [{
    "@type": "@builder.io/mitosis/node",
    "name": "button",
    "bindings": { "onClick": { "bindingType": "function", "code": "state.count = state.count + 1", "type": "single" } }
  }]
}
```

A target serialises that IR; React gets a `useState` hook and JSX handler:

```tsx
function Greeting(props) {
  const [count, setCount] = useState(() => 0);
  return <button onClick={(event) => setCount(count + 1)}>Hello {props.name}: {count}</button>;
}
```

## 2. Anatomy of a component

A component lives in its own file, uses `.lite.tsx` (projects also recognise
`.lite.jsx`), has **one default export**, and is a plain function returning JSX. The
parameter is conventionally `props`; destructuring it is not supported (see section 4).

```tsx
import { For, Show, useStore } from '@builder.io/mitosis';

export default function MyComponent(props) {
  const state = useStore({
    newItemName: 'New item',
    list: ['hello', 'world'],
    addItem() { state.list = [...state.list, state.newItemName]; },
  });

  return (
    <div>
      <Show when={props.showInput}>
        <input value={state.newItemName} onChange={(event) => (state.newItemName = event.target.value)} />
      </Show>
      <button onClick={() => state.addItem()}>Add list item</button>
      <For each={state.list}>{(item) => <div>{item}</div>}</For>
    </div>
  );
}
```

Imports from `@builder.io/mitosis` provide the special hooks and control-flow components
and are stripped from generated imports. Other imports are carried into the output;
relative `.lite` component imports are rewritten to the target extension by project
compilation.

## 3. State

### `useStore`

`useStore` takes an object literal; its properties become component state, and the
component re-renders when they change. **The variable name must be `state`**; generated
code refers to `state.<property>`. The object may define methods, getters and setters.

```tsx
import { useStore } from '@builder.io/mitosis';

export default function MyComponent(props) {
  const state = useStore({
    _name: '',
    get name() { return state._name || props.name || 'Steve'; },
    setName(name: string) { state._name = name; },
  });
  return (
    <div>
      <h2>Hello, {state.name}</h2>
      <input onInput={(event) => state.setName(event.target.value)} value={state.name} />
    </div>
  );
}
```

### `useState`

`useState` creates one piece of state with React-style array destructuring. The setter
call is rewritten into a state assignment in the IR.

```tsx
export default function MyComponent() {
  const [name, setName] = useState('Steve');
  return (
    <div>
      <h2>Hello, {name}</h2>
      <input onInput={(event) => setName(event.target.value)} value={name} />
    </div>
  );
}
```

Initial state values must be literal JSON-serialisable data (strings, numbers, booleans,
arrays, objects, `null`) in portable JSX Lite. Values computed from `props` or a function
call cannot be inlined; use a getter or assign in `onMount` (see
[Gotchas](#10-gotchas-and-limitations)).

## 4. Props

Props are read from the `props` parameter: `props.name`, `props.items`, and the special
`props.children`. `props.children` is intended for rendering; you cannot directly iterate
over it in JSX because it is not an array you can `<For>` over in every target.

```tsx
export default function MyComponent(props) {
  return <div>{props.children}</div>;
}
```

Default props are declared with `useDefaultProps`, taking an object literal:

```tsx
import { useDefaultProps } from '@builder.io/mitosis';

export default function Button(props) {
  useDefaultProps({
    text: 'default text',
    onClick: () => { console.log('hi'); },
  });
  return (
    <button onClick={(event) => props.onClick(event)} type="button">{props.text}</button>
  );
}
```

The hooks documentation also shows `useDefaultProps` outside the component body; module-level
and body calls merge into the same defaults, with body values winning.

### Why destructuring is not supported

The parameter must stay as `props`; destructuring it (including defaults and `...rest`)
is not supported by the JSX Lite compiler. Put defaults in `useDefaultProps`, derived
values in component code or a getter.

## 5. Control flow

Control flow is static like Solid: use `<Show>` and `<For>` instead of arbitrary
JavaScript around JSX.

### `<Show>`

`<Show>` takes `when` and optionally `else`:

```tsx
export default function MyComponent(props) {
  return (
    <Show when={props.showContents} else={<span>Hidden</span>}>
      Hello, I may or may not show!
    </Show>
  );
}
```

A ternary in JSX children expresses the same condition:
`{props.ok ? <b>yes</b> : <span>no</span>}`.

### `<For>`

`<For>` takes a singular `each` prop and a child function receiving the item and,
optionally, its index. `<Fragment>` accepts a `key` prop, typically as the direct child
of a `<For>`:

```tsx
import { For, Fragment, useStore } from '@builder.io/mitosis';

export default function BasicForFragment() {
  const state = useStore({ myArray: [1, 2, 3] });
  return (
    <For each={state.myArray}>
      {(option, index) => (
        <Fragment key={`key-${option}`}>
          <span>{option}</span>
        </Fragment>
      )}
    </For>
  );
}
```

### `<Slot>` and named slots

Named slots are passed as props and projected with `props.<name>` or `<Slot name>`.
A slot may carry fallback content rendered when the slot is not provided:

```tsx
import { Slot } from '@builder.io/mitosis';

export default function Layout(props) {
  return (
    <div className="layout">
      <div className="top"><Slot name="top">Top default</Slot></div>
      <div className="left"><Slot name="left" /></div>
      <Slot>Default child</Slot>
    </div>
  );
}
```

## 6. Styling

### The `css` prop

The `css` prop takes CSS properties in `camelCase`, values as CSS strings. Media queries
are top-level keys in the object:

```tsx
export default function ResponsiveExample() {
  return (
    <div css={{
      marginTop: '10px',
      '@media (max-width: 500px)': { marginTop: '0px' },
    }} />
  );
}
```

### `useStyle`

`useStyle` adds extra CSS. It can be called inside the component body or outside it:

```tsx
useStyle(`button { font-size: 12px; outline: 1px solid black; }`);
```

### Importing a `.css` file

Imports inside a component are normally passed to the output, so a side-effect CSS
import works. The CLI only moves `.ts` and `.js` files to the output directory; move the
`.css` file yourself.

```tsx
import "./my-component.css";

export default function CSSExample() {
  return <div class="my-component" />;
}
```

### Headless components and `class` vs `className`

Headless components carry no fixed style; load the stylesheet in the consuming app and
use `class` or `data-*` attributes. Mitosis prefers `class` but accepts `className`. If
both are used in one component the original attempts to merge them; use only one
(preferably `class`).

## 7. Lifecycle

`onInit` runs custom code before the component mounts, before `onMount`. `onMount` runs
once after the component mounts. Without a dependency array, `onUpdate` runs on every
update/render; with a non-empty dependency array it runs whenever a dependency changes.
`onUnMount` runs cleanup when the component is removed.

```tsx
import { onInit, onMount, onUnMount, onUpdate, useStore } from '@builder.io/mitosis';

export default function MyComponent() {
  const state = useStore({ a: 'a', b: 'b' });
  onInit(() => { alert('First: I have init!'); });
  onMount(() => { alert('Second: I have mounted!'); });
  onUpdate(() => { console.log('Runs on every update/rerender'); });
  onUpdate(() => { console.log('Runs when a or b changes', state.a, state.b); }, [state.a, state.b]);
  onUnMount(() => { alert('I have been removed!'); });
  return <div>Hello world</div>;
}
```

### `useRef`

`useRef` holds a reference to a rendered DOM element; attach it with `ref`. Do not name
the ref variable `ref`: it conflicts with Vue's `ref`. The original hooks page also
reserves a section for `forwardRef` for React.

```tsx
import { Show, useRef, useStore } from '@builder.io/mitosis';

export default function MyComponent(props) {
  const inputRef = useRef<HTMLInputElement>(null);
  const state = useStore({
    name: 'Steve',
    onBlur() { inputRef.current?.focus(); },
    get lowerCaseName() { return state.name.toLowerCase(); },
  });
  return (
    <div>
      <Show when={props.showInput}>
        <input ref={inputRef} value={state.name} onBlur={() => state.onBlur()}
          onChange={(event) => (state.name = event.target.value)} />
      </Show>
      Hello {state.lowerCaseName}!
    </div>
  );
}
```

## 8. Context

A Mitosis context is created in its own file whose name ends with `context.lite.ts`
(`*.context.lite.ts`). Its default export is a `createContext` call returning the context
object; methods and getters on it may use `this`.

```ts
// simple.context.lite.ts
import { createContext } from '@builder.io/mitosis';

export default createContext({
  foo: 'bar',
  get fooUpperCase() { return this.foo.toUpperCase(); },
  someMethod() { return this.fooUpperCase.toLowerCase(); },
  content: null,
  context: {} as any,
  state: {},
});
```

Consume with `useContext`, provide with `setContext`, or use the
`<Context.Provider value>` JSX form:

```tsx
import { setContext, useContext } from '@builder.io/mitosis';
import Context from './simple.context.lite';

export default function ComponentWithContext(props: { content: string }) {
  const foo = useContext(Context);
  setContext(Context, { foo: 'baz', content() { return props.content; } });
  return <Context.Provider value={{ bar: 'baz' }}>{foo.value}</Context.Provider>;
}
```

## 9. Target-specific code: `useTarget`

`useTarget` returns a variable value or runs a function based on the target being
generated; `default` is the fallback when the target is not listed.

```tsx
import { onMount, useTarget, useStore } from '@builder.io/mitosis';

export default function MyName() {
  const state = useStore({
    get name() {
      const prefix = useTarget<string | number | boolean>({ default: 'Default str', react: 123, angular: true, vue: 'v' });
      return prefix + 'foo';
    },
  });
  onMount(() => {
    useTarget({
      react: () => { console.log('react'); },
      qwik: () => { console.log('qwik'); },
      default: () => { console.log('the rest'); },
    });
  });
  return <div>{state.name}</div>;
}
```

## 10. Gotchas and limitations

### Defining variables with the same name as a state property shadows it

**What fails.** A local variable with the same name as a state property can be rewritten
or forwarded as the state value: `const foo = state.foo` becomes `const foo = foo`.

```tsx
export default function MyComponent() {
  const state = useStore({ foo: 'bar', doSomething() { const foo = state.foo; } });
}
```

**What to do instead.** Use a different variable name (`const foo_ = state.foo;`).

### Async methods cannot be defined on `state`

**What fails.** The original parser rejects `async` methods inside `useStore`:

```tsx
export default function MyComponent() {
  const state = useStore({ async doSomethingAsync(event) { return; } });
}
```

**What to do instead.** Use an immediately invoked async function inside a normal method:

```tsx
export default function MyComponent() {
  const state = useStore({
    doSomethingAsync(event) {
      void (async function () { const response = await fetch(); })();
    },
  });
}
```

### Can't assign `props` to initial state

**What fails.** Referencing `props` in the initial `useStore` / `useState` value is
rejected by the original parser because state must start as static data.

```tsx
export default function MyComponent(props) {
  const state = useStore({ text: props.text });
}
```

**What to do instead.** Initialise to a literal and sync in `onMount`:

```tsx
export default function MyComponent(props) {
  const state = useStore({ text: null });
  onMount(() => { state.text = props.text; });
}
```

### Can't assign function output to initial state

**What fails.** Initial state values must be valid JSON, so `kebabCase('Steve')` cannot
be inlined:

```tsx
import { kebabCase } from 'lodash';
export default function MyComponent() {
  const state = useStore({ name: kebabCase('Steve') });
}
```

**What to do instead.** Use a getter for computed values:

```tsx
import { kebabCase } from 'lodash';
export default function MyComponent() {
  const state = useStore({ get name() { return kebabCase('Steve'); } });
  return <div>{state.name}</div>;
}
```

### Can't destructure assignment from `state`

**What fails.** Destructuring assignment from `state` is unsupported and ignored by the
original compiler:

```tsx
export default function MyComponent() {
  const state = useStore({ foo: '1' });
  onMount(() => { const { foo } = state; });
}
```

**What to do instead.** Read properties one at a time (`const foo = state.foo;`).

### Can't set default props with destructuring

**What fails.** Default values written by destructuring the props parameter are ignored:
`function MyComponent({ color = 'blue' })`.

```tsx
export default function MyComponent({ color = 'blue' }) {
  return <div>{color}</div>;
}
```

**What to do instead.** Define a constant and fall back to it, or use `useDefaultProps`:

```tsx
const DEFAULT_VALUES = { color: 'blue' };
export default function MyComponent(props) {
  return <div>{props.color || DEFAULT_VALUES.color}</div>;
}
```

### Can't destructure props as `...rest`

**What fails.** A `...rest` parameter on props destructuring is not supported:

```tsx
export default function MyComponent({ children, ...rest }) {
  return <div {...rest}>{children}</div>;
}
```

**What to do instead.** Keep the `props` parameter and pass props explicitly.

## 11. What mitosis-rs supports today

Verified against this repository, not the Builder docs. The parser is
`crates/core/src/builder/mod.rs` (on oxc, `parse.rs`); the IR is `ir.rs`; target
generators are in `codegen/`.

### Support matrix

**Supported** = parsed into IR and emitted by generators. **Partial** = some documented
forms work, a form is dropped or emitted wrongly. **Missing** = not parsed; several are
*accepted but dropped*, the most dangerous case.

| feature | status | evidence and gaps in mitosis-rs |
|---|---|---|
| `useStore` | supported | `collect_state` (`builder/mod.rs:574-672`) and `collect_object_state` (`674-743`) build properties, methods, getters/setters; `props-getters` challenge. Binding name `state` is still required in practice (not enforced); `state.x++` in a modern React inline handler emits invalid output — write `state.x = state.x + 1` |
| `useState` | supported | array destructuring and setter rewriting in `collect_state`; `counter`, `form` fixtures; gate t2/t9 |
| `useRef` | supported | builder collects `useRef<T>(argument)` into IR `refs` (`builder/mod.rs:1723-1740`, test ~2964); `refs_of`/`is_forward_ref` (`codegen/mod.rs:225-252`) feed target idioms: React/RN/Preact/RSC/Taro/Mitosis `useRef`, Vue `ref` + template ref, Svelte `let` + `bind:this`, Solid `createSignal` + `ref={setter}`, Lit `@query` (modern and compat), Alpine `x-ref`; `use-ref` challenge. Other targets (html, angular, qwik, stencil, marko, swift, webcomponent, template, liquid) emit safe no-op ref stubs (`{ current: null }` / Swift `Optional<Any>.none`, Liquid drops ref bindings) and drop ref attributes instead of dangling identifiers; no real DOM ref binding there |
| `useStyle` | supported | builder `collect_style` (`builder/mod.rs:1633-1675`, adjusted in later merges) parses file-level and body `useStyle(\`...\`)` calls into IR `style` and concatenates multiple calls with a newline in collected order (missing argument, interpolated templates and non-literals are rejected); `component_style` / `merge_component_style` (`codegen/css.rs:355-400`) feed the stylesheet per target: React/Solid/Preact/RSC/Taro style tag, Vue `<style scoped>`, Svelte/HTML style block, Qwik `useStylesScoped`, Angular styles array, Stencil styles, webcomponent/customElement shadow DOM style; `use-style` challenge. Lit (modern static styles / compat style tag), Alpine, Liquid (static rules preserved; dynamic css-prop values omitted), Marko, template and mitosis passthrough also emit useStyle; React Native and Swift have no CSS stylesheet model; `use-style-combined` challenge |
| `onInit` | supported | `collect_hooks` (`builder/mod.rs:745-830`) treats `onInit(...)` like `onMount(...)` (same IR slot), so every target that emits `onMount` emits it; `hook-oninit` challenge |
| `onMount` | supported | `collect_hooks` stores `{code, onSSR}`; `hook-onmount` challenge; React emits `useEffect(..., [])` |
| `onUnMount` | supported | `hooks.onUnMount` in `collect_hooks`; `hook-onunmount` challenge; React emits cleanup |
| `onUpdate` | supported | non-empty dependency array parsed into `{code, deps, depsArray}` (`hook-onupdate`); no dependency array (`onUpdate(fn)`) and empty `[]` both run on every update with distinct IR shapes and emit React `useEffect(fn)` without deps, Vue `updated()`, Solid `createEffect(fn)` and Svelte `afterUpdate`; `hook-onupdate-all` challenge covers all three forms |
| `useDefaultProps` | supported | object literal inside the component body or at module top level is parsed and merged into `defaultProps` (`collect_default_props`, `builder/mod.rs:1664-1710`); body values win on conflicts; `props-defaults` and `default-props-toplevel` challenges green on 21/21 targets |
| `useTarget` | supported | `scan_use_targets` (`builder/mod.rs:337-440`) parses object-literal branches into IR `targetBlocks` (`ir.rs:31`); `resolve_target_blocks` (`codegen/mod.rs:132-213`) picks the emitting target's branch or `default` before any target generator runs; `use-target` challenge. Literal identifier keys and function branches work, and the scanner handles regex literals, comments and template interpolations; nested calls, standalone top-level statements and computed/spread keys are rejected/not supported, and a target absent without `default` is an error |
| `useMetadata` | supported | `collect_metadata` (`builder/mod.rs:297-409`) parses top-level and in-body calls into `meta.useMetadata` (nested objects, arrays and primitives); `meta-usemetadata` challenge; Lit reads `tagName`, RSC reads `rsc.componentType` |
| `createContext` | supported | `parse_context_module` (`builder/mod.rs:191-330`) parses `*.context.lite.ts` default `createContext({...})` objects, strips TS annotations from getters/methods, and `is_context_path` (`project.rs:61-73`) accepts context modules; `render_context_object` and target emitters (`codegen/mod.rs:219-304`, react/solid/svelte/vue/html) emit plain `.js` context modules with each target primitive (React/Solid `createContext`, Vue/Svelte `Symbol` key + default object, HTML no-op placeholder); consumers rewrite imports to `.context.js`. Fixture `testdata/project-context/` builds for react/solid/svelte/vue/html; `reactive: true`, computed keys and top-level declarations/foreign imports are explicitly rejected with clear errors (`reactive: false` accepted), and other targets return an explicit unsupported error |
| `useContext` | supported | `collect_context` (`builder/mod.rs:410-459`) records variable, context name and traced import path; `context-basic`, `ctx-theme`, `ctx-multi-fields`, `ctx-show` challenges. Identifier binding only: destructuring `const {x} = useContext(...)` is ignored |
| `setContext` | supported | `collect_set_context` (`builder/mod.rs:461-502`) parses `setContext(Context, value)` and `setContext('key', value)`; codegen emits provider wrappers/target equivalents (React provider, Vue `provide`, Svelte `setContext`). A malformed one-argument call is silently skipped |
| `Show` | supported | `<Show when>` and `else={...}` populate `Show` with `meta.else` (`build_element`/`collect_show_else_attr`, `builder/mod.rs:936-1102`; ternaries via `build_conditional_show`); `show-else` challenge emits the fallback in React, Vue, Svelte, Solid and Angular |
| `For` | supported | `build_for_children` (`builder/mod.rs:1104-1155`) reads item, index and collection names into scope; `key` on `<For>` is stored as a binding (`build_element`, `builder/mod.rs:936-1102`) and emitted **only in standard mode** as a key on React/Solid children, keyed `each` in Svelte, `:key` on the rendered child in Vue standard mode (compat keeps the template key) and `trackBy` in Angular (child key wins); `--compat` drops `key` in the IR and output like the original (`build_compat`), keeping existing goldens byte-identical; `for-key`, `loop-index-key-text`, `loop-nested-index`, `loop-filtered` challenges |
| `Slot` | supported | `<Slot name>`, default slot, element fallback and plain-text fallback work (`slot-fallback`, `slot-named`, `slot-text-fallback`); plain-text and mixed fallbacks emit quoted/escaped JS string literals in React/Preact/RSC/Taro, and other targets use their native slot/fallback syntax |
| `Fragment` | supported | `<Fragment>` and its `key` binding are in IR and no target emits a literal `<Fragment>` tag (all 21 targets verified on `fragment-keyed`): React/Preact/Solid attach the key to rendered elements, React Native transfers a single-child key or uses keyed `React.Fragment` for multi-child, Svelte uses keyed each, Vue places keys on the rendered child in standard mode and emits a valid key expression in compat, Angular renders children in place via `<ng-container>` with `trackBy`, and Qwik/Stencil/Alpine/Marko/Mitosis/RSC/Taro translate children without a literal Fragment; Lit has no loop key (IR gap), Swift/html/customElement/webcomponent/liquid/template have no keyed-loop concept; `fragment-keyed` challenge |
| `css` | supported | flat `css={{...}}` and media-query keys (`@media ...`) compile through the shared parser, rule renderer and hoister (`parse_css_object`, `css_rule_lines`, `hoist_media_css`, `parse_level_with_dynamic`, `codegen/css.rs:168-760`); nested dynamic declarations are preserved via class-scoped `--<class>-dyn-N` inline custom properties referenced by the media/conditional block; media blocks render in the CSS targets and hoist to a generated class plus style tag in React/Solid/Preact/RSC/Taro, with a `?? ""` guard on merged dynamic class bindings; non-React/Solid targets route dynamic declarations to inline style bindings/CSS strings (no duplicate `class` attrs), Angular declares `@Input` for dynamic-style-only props, and Alpine/Liquid recurse into child CSS nodes. React Native strips nested media blocks while keeping flat styles, Liquid omits dynamic style bindings, and Swift emits no CSS. Fixtures `media-query`, `media-query-dynamic`, `media-query-nested` cover all targets modern+compat |
| `class` / `className` | supported | `class` is preserved and `className` normalised to `class` (`build_element`, `class_part`/`merge_class_attribute` in `builder/mod.rs`); when both appear they are joined in source order: static+static as one string, static+expression as `"static " + ((expr) ?? "")` (null/undefined adds no token), expression+expression separated by a space, and the node carries at most one class entry; function-valued class merge is rejected with `attr.class`; `class-and-classname` challenge; verified in React, Vue, Svelte, Solid, HTML and the css generated-class path |

Counts: **20 supported**, **0 partial**, **0 missing** (20 features).

### Other checked points

- **`props.children`** — supported: rendered as children (`testdata/components/slots.lite.tsx`).
- **`forwardRef`** — supported: builder parses `forwardRef(function ...)`, const arrow, `export const` and anonymous default wrappers (`builder/mod.rs:250-335`); React/RN emit native `React.forwardRef`, Preact adapts the import, Mitosis preserves it; Svelte/Vue/Solid/Lit/Alpine approximate forwarding via ref prop/refs (not true parent forwarding); other targets emit safe no-op ref stubs and drop ref attributes instead of dangling identifiers; `forward-ref` challenge.
- **`<Context.Provider value>`** — not special-cased: a member tag is stored literally as `Context.Provider`, so React emits it as-is while other targets emit an unknown tag; `setContext` is the portable form.
- **Imported CSS** — side-effect imports get `kind: "sideEffect"` and are preserved in output, but project build does not copy the `.css` file.
- **`.context.lite.ts`** — supported as a context module compiled to per-target `.js` context primitives; the project file list must include it (the fixture config lists `**/*.context.lite.ts`); HTML emits a no-op placeholder with no runtime context.
- **Accepted where the original rejects** — `props` in initial state, function calls in initial state, and `async` state methods are preserved into IR/output without the original's validation; section 10 still describes the portable subset.
- **Explicit parse errors** — JSX attribute spreads, spreads in `useStore`/`useState` objects, generator state methods, and non-representable hook statements fail with a file/field/reason message (`crates/core/tests/builder_fehler.rs`).

### Evidence and its limits

`docs/COMPAT.md` defines the two modes: standard (default, fixes known original quirks)
and `--compat` (byte-exact original output). `docs/ADAPTER-TESTS.md` defines nine cases
per language adapter; `t9` compares all 21 targets against stored goldens.
`testdata/components/` holds six shared fixtures (`button`, `counter`, `form`, `list`,
`repro`, `slots`), and `testdata/gate/REPORT.md` reports **90/90 passed** (30 inputs
across 5 targets plus 60 generated semantic traps). That is the parity claim for the
covered corpus.

Those six fixtures cover `useState`, basic `useStore`, `css` declarations, `<Show>`,
`<For>`, props, attributes and `props.children`; they do **not** exercise
top-level `useDefaultProps`. `testdata/project-context/` adds a
project fixture with a `theme.context.lite.ts` module and a consuming component.
`testdata/challenges/` adds context, slots, hooks, loops, defaults, metadata,
`useTarget` (`use-target`), media queries (`media-query`, `media-query-dynamic`,
`media-query-nested`), refs (`use-ref`, `forward-ref`), `useStyle` (`use-style`, `use-style-combined`), `useDefaultProps` (`default-props-toplevel`), `onUpdate` (`hook-onupdate-all`), `Slot` (`slot-text-fallback`), `class`/`className` (`class-and-classname`), `Fragment` (`fragment-keyed`) and
control-flow fallbacks, including `hook-oninit`,
`meta-usemetadata`, `show-else` and `for-key`; original-matching challenges are compared
live against the original by `scripts/challenges.py` (`hook-oninit` uses the shared
`onMount` IR slot, and `for-key` emits keys only in standard mode while `--compat` drops
them like the original). The 90/90 gate is not by itself proof that every JSX Lite
feature in this document works.

## 12. Where to read the original

- [Components](https://mitosis.builder.io/docs/components/) — state, methods, styling, control flow, children, fragments, slots.
- [Hooks](https://mitosis.builder.io/docs/hooks/) — `useRef`, `useStyle`, `onInit`, `onMount`, `onUnMount`, `onUpdate`, `useDefaultProps`, `useTarget`.
- [Context](https://mitosis.builder.io/docs/context/) — `.context.lite.ts`, `createContext`, `useContext`, `setContext`, `Context.Provider`.
- [Gotchas and limitations](https://mitosis.builder.io/docs/gotchas/) — mirror of section 10.
- [BuilderIO/mitosis](https://github.com/BuilderIO/mitosis) — original compiler and source of truth when documentation is ambiguous.
