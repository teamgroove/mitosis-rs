---
title: "JSX Lite"
description: "The .lite.tsx source language: components, state, props, control flow, styling, lifecycle and context - implemented across all 21 targets, byte-exact in --compat."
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
import works. A project build copies relative stylesheet imports
(`./card.css`, `./styles/base.css`, `../shared.css`, including query/fragment specifiers
resolved against the stripped file) from both components and transpiled non-Mitosis
JS/TS sources into every target output tree at the same relative path the import uses,
deduplicated per target; absolute paths and package imports (`@scope/pkg/style.css`) are
left to the consumer's bundler.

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

## 11. Compatibility

Every feature on this page is implemented and emitted. Where a section above names a fixture,
that fixture is the evidence: it compiles in every target and, where the original supports the
form, its output is compared against the original compiler.

Two modes, one compiler — details in [Two modes of operation](/docs/compat):

- **standard** (default) — the fixes are the product: keys on `<For>`, no `data-el`, scoped
  classes derived from the component name, a self-contained React store instead of `valtio`,
  no `on-change` import in Svelte.
- **`--compat`** — byte-identical to `@builder.io/mitosis-cli` 0.14.4, quirks included: one extra
  trailing newline, exit 1 on usage errors, and `<For key>` dropped again.

Parity is measured in `--compat`, because that is the only state in which a port can be proven
correct — a port that improves while porting can no longer tell an error from an intention:

| check | what it proves |
|---|---|
| `scripts/gate.sh` | 90 recorded cases byte-exact: 30 inputs × 5 targets plus 60 generated semantic traps |
| `scripts/compare.py` | all 21 targets against stored goldens |
| `scripts/challenges.py` | the corpus in `testdata/challenges/`, compared live against the original binary |

Type emission is opt-in and never touches compat: pass `--emit-types` with `--out-dir` and
one of the five targets below, or set `types: true` / `options.<target>.types` in the
project config. `--emit-types` is refused in `--compat`; compat bytes stay identical.

| Target | Typed component output | Type artifact | Untyped props |
|---|---|---|---|
| React | `.tsx` carrying `interface NameProps` and `props: NameProps` when `types: true` and `options.react.typescript: true`; otherwise `.jsx` | `<name>.d.ts` with `export interface NameProps` and the component function signature | `NameProps = any` in the declaration (`props: any` in a typed `.tsx`); the header says so |
| Solid | Same shape as React: `.tsx` with the inline interface when `options.solid.typescript: true`, `.jsx` otherwise | `<name>.d.ts` function signature | `NameProps = any`; the header says so |
| Vue | `.vue` with `<script lang="ts">` and `<script setup lang="ts">` using `defineProps<NameProps>()` (`withDefaults(...)` when defaults exist); runtime `props` array only for untyped components | `<name>.d.ts` declaring `DefineComponent<NameProps>` | runtime props stay `any`; `NameProps = any` in the declaration and the header says so |
| Svelte | `.svelte` with `<script lang="ts">` and typed `export let prop: T` (`T \| undefined = undefined` for optional props) | `<name>.d.ts` declaring the component class with `$$prop_def: NameProps` | `export let prop: any`; `NameProps = any` in the declaration and the header says so |
| Angular | `.ts` class with typed `@Input()` fields (`title!: string`, `count?: number`); `@Output()` stays `EventEmitter<any>` | `<name>.d.ts` declaring `NameProps` and the class fields | `@Input() prop!: any`; `NameProps = any` in the declaration and the header says so |
| every other target (`html`, `qwik`, `stencil`, `lit`, `preact`, `rsc`, `reactNative`, `webcomponent`, `customElement`, `alpine`, `liquid`, `marko`, `mitosis`, `template`, `swift`, `taro`) | unchanged untyped output | none: a types request fails with an error naming the target instead of emitting an empty file | not applicable |

Limits of the type vocabulary (documented, not solved): generics, conditional and mapped
types, event-handler signatures and polymorphic `as` props remain `Any` in the generated
types. A consumer who needs one of those writes that target by hand.

`<Context.Provider>` works per target: it is carried as JSX by React, React Native, Preact, RSC,
Taro, Solid and Mitosis; translated to `setContext`/`getContext` in Svelte, `provide`/`inject` in
Vue and `useContextProvider`/`useStore` in Qwik; and rejected with a clear compile error naming
the target for HTML, Angular, Stencil, Lit, Alpine, Liquid, Marko, template, Swift, webcomponent
and customElement, so `setContext` remains the portable form. One limit that is not about a mode:
the standard mode deliberately accepts a few forms the original rejects — a rejection is not a
feature.

## 12. Where to read the original

- [Components](https://mitosis.builder.io/docs/components/) — state, methods, styling, control flow, children, fragments, slots.
- [Hooks](https://mitosis.builder.io/docs/hooks/) — `useRef`, `useStyle`, `onInit`, `onMount`, `onUnMount`, `onUpdate`, `useDefaultProps`, `useTarget`.
- [Context](https://mitosis.builder.io/docs/context/) — `.context.lite.ts`, `createContext`, `useContext`, `setContext`, `Context.Provider`.
- [Gotchas and limitations](https://mitosis.builder.io/docs/gotchas/) — mirror of section 10.
- [BuilderIO/mitosis](https://github.com/BuilderIO/mitosis) — original compiler and source of truth when documentation is ambiguous.
