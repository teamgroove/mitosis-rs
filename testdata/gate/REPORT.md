# App replay

Build: `scripts/mine.sh`

Passed: 1/75

Fallback rate: not reported by this build

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 50 | `924268b2` | `status` | 1→2 |
| 50 | `a5209fc3` | `stderr` | text |
| 14 | `f035da76` | `stdout` | text, whitespace |
| 9 | `49c088c6` | `stdout` | lines missing |
| 1 | `6df3d290` | `stdout` | lines added |

## Failing cases

### button-html

Arguments: `button html`

at stdout, line 2, column 1, char 28: expected "⟨ ⟩ <template data-…", got "⟨<⟩template data-el…"

stdout:

```diff
  <button data-el="button-1">
-   <template data-el="div-1"><!-- props.label --></template>
+ <template data-el="div-1"><!-- props.label --></template>
  </button>
  <script>
-   (() => {
-     const state = {};
-     let props = {};
-     let context = null;
-     let nodesToDestroy = [];
-     let pendingUpdate = false;
- 
-     function destroyAnyNodes() {
-       // destroy current view template refs before rendering again
-       nodesToDestroy.forEach((el) => el.remove());
-       nodesToDestroy = [];
-     }
- 
-     // Function to update data bindings and loops
-     // call update() when you mutate state and need the updates to reflect
-     // in the dom
-     function update() {
-       if (pendingUpdate === true) {
-         return;
-       }
-       pendingUpdate = true;
- 
-       document.querySelectorAll("[data-el='button-1']").forEach((el) => {
-         el.removeEventListener("click", onButton1Click);
-         el.addEventListener("click", onButton1Click);
-       });
- 
-       document.querySelectorAll("[data-el='div-1']").forEach((el) => {
-         renderTextNode(el, props.label);
-       });
- 
-       destroyAnyNodes();
- 
-       pendingUpdate = false;
-     }
- 
-     // Event handler for 'click' event on button-1
-     function onButton1Click(event) {
-       props.onClick && props.onClick(event);
-     }
- 
-     // Update with initial state on first load
-     update();
- 
-     // Helper text DOM nodes
-     function renderTextNode(el, text) {
-       const textNode = document.createTextNode(text);
-       if (el?.scope) {
-         textNode.scope = el.scope;
-       }
-       if (el?.context) {
-         child.context = el.context;
-       }
-       el.after(textNode);
-       nodesToDestroy.push(el.nextSibling);
-     }
-   })();
+ (() => {
+ const state = {};
+ let props = {};
+ let context = null;
+ let nodesToDestroy = [];
+ let pendingUpdate = false;
+ function destroyAnyNodes() {
+ // destroy current view template refs before rendering again
+ nodesToDestroy.forEach((el) => el.remove());
+ nodesToDestroy = [];
+ }
+ // Function to update data bindings and loops
+ // call update() when you mutate state and need the updates to reflect
+ // in the dom
+ function update() {
+ if (pendingUpdate === true) {
+ return;
+ }
+ pendingUpdate = true;
+ document.querySelectorAll("[data-el='button-1']").forEach((el) => {
+ el.removeEventListener("click", onButton1Click);
+ el.addEventListener("click", onButton1Click);
+ });
+ document.querySelectorAll("[data-el='div-1']").forEach((el) => {
+ renderTextNode(el, props.label);
+ });
+ destroyAnyNodes();
+ pendingUpdate = false;
+ }
+ // Event handler for 'click' event on button-1
+ function onButton1Click(event) {
+ props.onClick && props.onClick(event);
+ }
+ // Update with initial state on first load
+ update();
+ // Helper text DOM nodes
+ function renderTextNode(el, text) {
+ const textNode = document.createTextNode(text);
+ if (el?.scope) {
+ textNode.scope = el.scope;
+ }
+ if (el?.context) {
+ child.context = el.context;
+ }
+ el.after(textNode);
+ nodesToDestroy.push(el.nextSibling);
+ }
+ })();
  </script>
- 
```

### button-react

Arguments: `button react`

at stdout (lines missing), line 13, length 221 expected, 220 got

stdout:

```diff
  ⋮
  }
  
  export default Button;
- 
```

### button-solid

Arguments: `button solid`

at stdout (lines missing), line 10, length 174 expected, 173 got

stdout:

```diff
  ⋮
  }
  
  export default Button;
- 
```

### button-svelte

Arguments: `button svelte`

at stdout, line 2, column 1, char 9: expected "⟨ ⟩ export let onCl…", got "⟨e⟩xport let onClic…"

stdout:

```diff
  <script>
-   export let onClick;
-   export let label;
+ export let onClick;
+ export let label;
  </script>
  
  <button
-   on:click={(event) => {
-     onClick && onClick(event);
-   }}>{label}</button
+ on:click={(event) => {
+   onClick && onClick(event);
+ }}>{label}</button
  >
```

### button-vue

Arguments: `button vue`

at stdout, line 5, column 1, char 83: expected "⟨ ⟩ <button @click=…", got "⟨<⟩button @click=\"a…"

stdout:

```diff
  ⋮
  Could not replace node.
  Could not replace node.
  <template>
-   <button @click="async (event) => props.onClick && props.onClick(event)">
-     {{ props.label }}
-   </button>
+ <button @click="async (event) => props.onClick && props.onClick(event)">
+ {{ props.label }}
+ </button>
  </template>
  
  <script>
  export default defineComponent({
-   name: "button",
- 
-   props: ["onClick", "label"],
+ name: "button",
+ props: ["onClick", "label"],
  });
  </script>
```

### counter-html

Arguments: `counter html`

at stdout, line 2, column 1, char 18: expected "⟨ ⟩ <button data-el…", got "⟨<⟩button data-el=\"…"

stdout:

```diff
  <div class="div">
-   <button data-el="button-1">+</button>
-   <template data-el="show">
-     <span>
-       <template data-el="div-1"><!-- state.count --></template>
-     </span>
-   </template>
- 
-   <template data-el="for">
-     <p>
-       <template data-el="div-2"><!-- item --></template>
-     </p>
-   </template>
+ <button data-el="button-1">+</button>
+ <template data-el="show">
+ <span>
+ <template data-el="div-1"><!-- state.count --></template>
+ </span>
+ </template>
+ <template data-el="for">
+ <p>
+ <template data-el="div-2"><!-- item --></template>
+ </p>
+ </template>
  </div>
  <style>
-   .div {
-     color: red;
-     padding: 8px;
-   }
+ .div {
+   color: red;
+   padding: 8px;
+ }
  </style>
  <script>
-   (() => {
-     const state = { count: 0, items: ["a", "b"] };
- 
-     let context = null;
-     let nodesToDestroy = [];
-     let pendingUpdate = false;
- 
-     function destroyAnyNodes() {
-       // destroy current view template refs before rendering again
-       nodesToDestroy.forEach((el) => el.remove());
-       nodesToDestroy = [];
-     }
- 
-     // Function to update data bindings and loops
-     // call update() when you mutate state and need the updates to reflect
-     // in the dom
-     function update() {
-       if (pendingUpdate === true) {
-         return;
-       }
-       pendingUpdate = true;
- 
-       document.querySelectorAll("[data-el='button-1']").forEach((el) => {
-         el.removeEventListener("click", onButton1Click);
-         el.addEventListener("click", onButton1Click);
-       });
- 
-       document.querySelectorAll("[data-el='show']").forEach((el) => {
-         const whenCondition = state.count > 0;
-         if (whenCondition) {
-           showContent(el);
-         }
-       });
- 
-       document.querySelectorAll("[data-el='div-1']").forEach((el) => {
-         renderTextNode(el, state.count);
-       });
- 
-       document.querySelectorAll("[data-el='for']").forEach((el) => {
-         let array = state.items;
-         renderLoop(el, array, "item");
-       });
- 
-       document.querySelectorAll("[data-el='div-2']").forEach((el) => {
-         const item = getScope(el, "item");
-         renderTextNode(el, item);
-       });
- 
-       destroyAnyNodes();
- 
-       pendingUpdate = false;
-     }
- 
-     // Event handler for 'click' event on button-1
-     function onButton1Click(event) {
-       state.count = state.count + 1;
-       update();
-     }
- 
-     // Update with initial state on first load
-     update();
- 
-     function showContent(el) {
-       // https://developer.mozilla.org/en-US/docs/Web/API/HTMLTemplateElement/content
-       // grabs the content of a node that is between <template> tags
-       // iterates through child nodes to register all content including text elements
-       // attaches the content after the template
- 
-       const elementFragment = el.content.cloneNode(true);
-       const children = Array.from(elementFragment.childNodes);
-       children.forEach((child) => {
-         if (el?.scope) {
-           child.scope = el.scope;
-         }
-         if (el?.context) {
-           child.context = el.context;
-         }
-         nodesToDestroy.push(child);
-       });
-       el.after(elementFragment);
-     }
- 
-     // Helper text DOM nodes
-     function renderTextNode(el, text) {
-       const textNode = document.createTextNode(text);
-       if (el?.scope) {
-         textNode.scope = el.scope;
-       }
-       if (el?.context) {
-         child.context = el.context;
-       }
-       el.after(textNode);
-       nodesToDestroy.push(el.nextSibling);
-     }
- 
-     // Helper to render loops
-     function renderLoop(template, array, itemName, itemIndex, collectionName) {
-       const collection = [];
-       for (let [index, value] of array.entries()) {
-         const elementFragment = template.content.cloneNode(true);
-         const children = Array.from(elementFragment.childNodes);
-         const localScope = {};
-         let scope = localScope;
-         if (template?.scope) {
-           const getParent = {
-             get(target, prop, receiver) {
-               if (prop in target) {
-                 return target[prop];
-               }
-               if (prop in template.scope) {
-                 return template.scope[prop];
-               }
-               return target[prop];
-             },
-           };
-           scope = new Proxy(localScope, getParent);
-         }
-         children.forEach((child) => {
-           if (itemName !== undefined) {
-             scope[itemName] = value;
-           }
-           if (itemIndex !== undefined) {
-             scope[itemIndex] = index;
-           }
-           if (collectionName !== undefined) {
-             scope[collectionName] = array;
-           }
-           child.scope = scope;
-           if (template.context) {
-             child.context = template.context;
-           }
-           this.nodesToDestroy.push(child);
-           collection.unshift(child);
-         });
-         collection.forEach((child) => template.after(child));
-       }
-     }
- 
-     function getScope(el, name) {
-       do {
-         let value = el?.scope?.[name];
-         if (value !== undefined) {
-           return value;
-         }
-       } while ((el = el.parentNode));
-     }
-   })();
+ (() => {
+ const state = { count: 0, items: ["a", "b"] };
+ let context = null;
+ let nodesToDestroy = [];
+ let pendingUpdate = false;
+ function destroyAnyNodes() {
+ // destroy current view template refs before rendering again
+ nodesToDestroy.forEach((el) => el.remove());
+ nodesToDestroy = [];
+ }
+ // Function to update data bindings and loops
+ // call update() when you mutate state and need the updates to reflect
+ // in the dom
+ function update() {
+ if (pendingUpdate === true) {
+ return;
+ }
+ pendingUpdate = true;
+ document.querySelectorAll("[data-el='button-1']").forEach((el) => {
+ el.removeEventListener("click", onButton1Click);
+ el.addEventListener("click", onButton1Click);
+ });
+ document.querySelectorAll("[data-el='show']").forEach((el) => {
+ const whenCondition = state.count > 0;
+ if (whenCondition) {
+ showContent(el);
+ }
+ });
+ document.querySelectorAll("[data-el='div-1']").forEach((el) => {
+ renderTextNode(el, state.count);
+ });
+ document.querySelectorAll("[data-el='for']").forEach((el) => {
+ let array = state.items;
+ renderLoop(el, array, "item");
+ });
+ document.querySelectorAll("[data-el='div-2']").forEach((el) => {
+ const item = getScope(el, "item");
+ renderTextNode(el, item);
+ });
+ destroyAnyNodes();
+ pendingUpdate = false;
+ }
+ // Event handler for 'click' event on button-1
+ function onButton1Click(event) {
+ state.count = state.count + 1;
+ update();
+ }
+ // Update with initial state on first load
+ update();
+ function showContent(el) {
+ // https://developer.mozilla.org/en-US/docs/Web/API/HTMLTemplateElement/content
+ // grabs the content of a node that is between <template> tags
+ // iterates through child nodes to register all content including text elements
+ // attaches the content after the template
+ const elementFragment = el.content.cloneNode(true);
+ const children = Array.from(elementFragment.childNodes);
+ children.forEach((child) => {
+ if (el?.scope) {
+ child.scope = el.scope;
+ }
+ if (el?.context) {
+ child.context = el.context;
+ }
+ nodesToDestroy.push(child);
+ });
+ el.after(elementFragment);
+ }
+ // Helper text DOM nodes
+ function renderTextNode(el, text) {
+ const textNode = document.createTextNode(text);
+ if (el?.scope) {
+ textNode.scope = el.scope;
+ }
+ if (el?.context) {
+ child.context = el.context;
+ }
+ el.after(textNode);
+ nodesToDestroy.push(el.nextSibling);
+ }
+ // Helper to render loops
+ function renderLoop(template, array, itemName, itemIndex, collectionName) {
+ const collection = [];
+ for (let [index, value] of array.entries()) {
+ const elementFragment = template.content.cloneNode(true);
+ const children = Array.from(elementFragment.childNodes);
+ const localScope = {};
+ let scope = localScope;
+ if (template?.scope) {
+ const getParent = {
+ get(target, prop, receiver) {
+ if (prop in target) {
+ return target[prop];
+ }
+ if (prop in template.scope) {
+ return template.scope[prop];
+ }
+ return target[prop];
+ },
+ };
+ scope = new Proxy(localScope, getParent);
+ }
+ children.forEach((child) => {
+ if (itemName !== undefined) {
+ scope[itemName] = value;
+ }
+ if (itemIndex !== undefined) {
+ scope[itemIndex] = index;
+ }
+ if (collectionName !== undefined) {
+ scope[collectionName] = array;
+ }
+ child.scope = scope;
+ if (template.context) {
+ child.context = template.context;
+ }
+ this.nodesToDestroy.push(child);
+ collection.unshift(child);
+ });
+ collection.forEach((child) => template.after(child));
+ }
+ }
+ function getScope(el, name) {
+ do {
+ let value = el?.scope?.[name];
+ if (value !== undefined) {
+ return value;
+ }
+ } while ((el = el.parentNode));
+ }
+ })();
  </script>
- 
```

### counter-react

Arguments: `counter react`

at stdout (lines missing), line 24, length 482 expected, 481 got

stdout:

```diff
  ⋮
  }
  
  export default Counter;
- 
```

### counter-solid

Arguments: `counter solid`

at stdout (lines added), line 6, length 548 expected, 548 got

stdout:

```diff
  ⋮
  function Counter(props) {
    const [count, setCount] = createSignal(0);
  
+ 
    const [items, setItems] = createSignal(["a", "b"]);
  
    return (
  ⋮
  }
  
  export default Counter;
- 
```

### counter-svelte

Arguments: `counter svelte`

at stdout, line 2, column 1, char 9: expected "⟨ ⟩ import onChange…", got "⟨i⟩mport onChange f…"

stdout:

```diff
  <script>
-   import onChange from "on-change";
+ import onChange from "on-change";
  
-   count = 0;
-   items = ["a", "b"];
+ count = 0;
+ items = ["a", "b"];
  </script>
  
  <div class="div">
-   <button
-     on:click={(event) => {
-       state.count = state.count + 1;
-     }}>+</button
-   >
-   {#if state.count > 0}
-     <span>{state.count}</span>
-   {/if}
-   {#each state.items as item}
-     <p>{item}</p>
-   {/each}
+ <button
+ on:click={(event) => {
+   state.count = state.count + 1;
+ }}>+</button
+ >
+ {#if state.count > 0}
+ <span>{state.count}</span>
+ {/if}
+ {#each state.items as item}
+ <p>{item}</p>
+ {/each}
  </div>
  
  <style>
-   .div {
-     color: red;
-     padding: 8px;
-   }
+ .div {
+   color: red;
+   padding: 8px;
+ }
  </style>
```

### counter-vue

Arguments: `counter vue`

at stdout, line 7, column 1, char 131: expected "⟨ ⟩ <div class=\"div…", got "⟨<⟩div class=\"div\">"

stdout:

```diff
  ⋮
  Could not replace node.
  Could not replace node.
  <template>
-   <div class="div">
-     <button @click="async (event) => (state.count = state.count + 1)">+</button>
-     <template v-if="state.count > 0">
-       <span>{{ state.count }}</span>
-     </template>
- 
-     <template :key="index" v-for="(item, index) in state.items">
-       <p>{{ item }}</p>
-     </template>
-   </div>
+ <div class="div">
+ <button @click="async (event) => (state.count = state.count + 1)">+</button>
+ <template v-if="state.count > 0">
+ <span>{{ state.count }}</span>
  </template>
+ <template :key="index" v-for="(item, index) in state.items">
+ <p>{{ item }}</p>
+ </template>
+ </div>
+ </template>
  
  <script>
  export default defineComponent({
-   name: "counter",
- 
-   data() {
-     return { count: 0, items: ["a", "b"] };
-   },
+ name: "counter",
+ data() {
+ return { count: 0, items: ["a", "b"] };
+ },
  });
  </script>
  
  ⋮
```

### form-html

Arguments: `form html`

at stdout, line 3, column 1, char 75: expected "⟨ ⟩ (() => {", got "⟨(⟩() => {"

stdout:

```diff
  <form><input data-el="input-1" data-dom-state="input-2" /></form>
  <script>
-   (() => {
-     const state = { value: "" };
- 
-     let context = null;
-     let nodesToDestroy = [];
-     let pendingUpdate = false;
- 
-     function destroyAnyNodes() {
-       // destroy current view template refs before rendering again
-       nodesToDestroy.forEach((el) => el.remove());
-       nodesToDestroy = [];
-     }
- 
-     // Function to update data bindings and loops
-     // call update() when you mutate state and need the updates to reflect
-     // in the dom
-     function update() {
-       if (pendingUpdate === true) {
-         return;
-       }
-       pendingUpdate = true;
- 
-       document.querySelectorAll("[data-el='input-1']").forEach((el) => {
-         el.value = state.value;
- 
-         el.removeEventListener("change", onInput1Change);
-         el.addEventListener("change", onInput1Change);
-       });
- 
-       destroyAnyNodes();
- 
-       pendingUpdate = false;
-     }
- 
-     // Event handler for 'change' event on input-1
-     function onInput1Change(event) {
-       state.value = event.target.value;
-       update();
-     }
- 
-     // Update with initial state on first load
-     update();
-   })();
+ (() => {
+ const state = { value: "" };
+ let context = null;
+ let nodesToDestroy = [];
+ let pendingUpdate = false;
+ function destroyAnyNodes() {
+ // destroy current view template refs before rendering again
+ nodesToDestroy.forEach((el) => el.remove());
+ nodesToDestroy = [];
+ }
+ // Function to update data bindings and loops
+ // call update() when you mutate state and need the updates to reflect
+ // in the dom
+ function update() {
+ if (pendingUpdate === true) {
+ return;
+ }
+ pendingUpdate = true;
+ document.querySelectorAll("[data-el='input-1']").forEach((el) => {
+ el.value = state.value;
+ el.removeEventListener("change", onInput1Change);
+ el.addEventListener("change", onInput1Change);
+ });
+ destroyAnyNodes();
+ pendingUpdate = false;
+ }
+ // Event handler for 'change' event on input-1
+ function onInput1Change(event) {
+ state.value = event.target.value;
+ update();
+ }
+ // Update with initial state on first load
+ update();
+ })();
  </script>
- 
```

### form-react

Arguments: `form react`

at stdout, line 12, column 7, char 251: expected "      ⟨/⟩>", got "      ⟨ ⟩/>"

stdout:

```diff
  ⋮
        <input
          value={state.value}
          onChange={(event) => (state.value = event.target.value)}
-       />
+        />
      </form>
    );
  }
  
  export default Form;
- 
```

### form-solid

Arguments: `form solid`

at stdout (lines missing), line 17, length 292 expected, 291 got

stdout:

```diff
  ⋮
  }
  
  export default Form;
- 
```

### form-svelte

Arguments: `form svelte`

at stdout, line 2, column 1, char 9: expected "⟨ ⟩ import onChange…", got "⟨i⟩mport onChange f…"

stdout:

```diff
  <script>
-   import onChange from "on-change";
+ import onChange from "on-change";
  
-   value = "";
+ value = "";
  </script>
  
  <form><input bind:value={state.value} /></form>
```

### form-vue

Arguments: `form vue`

at stdout, line 4, column 1, char 59: expected "⟨ ⟩ <form>", got "⟨<⟩form>"

stdout:

```diff
  Could not replace node.
  Could not replace node.
  <template>
-   <form>
-     <input
-       :value="state.value"
-       @change="async (event) => (state.value = event.target.value)"
-     />
-   </form>
+ <form>
+ <input
+ :value="state.value"
+ @change="async (event) => (state.value = event.target.value)"
+ />
+ </form>
  </template>
  
  <script>
  export default defineComponent({
-   name: "form",
- 
-   data() {
-     return { value: "" };
-   },
+ name: "form",
+ data() {
+ return { value: "" };
+ },
  });
  </script>
```

### list-html

Arguments: `list html`

at stdout, line 2, column 1, char 5: expected "⟨ ⟩ <template data-…", got "⟨<⟩template data-el…"

stdout:

```diff
  <ul>
-   <template data-el="for">
-     <li>
-       <strong>
-         <template data-el="div-1"><!-- item.name --></template>
-       </strong>
-       <span>
-         <template data-el="div-2"><!-- item.description --></template>
-       </span>
-     </li>
-   </template>
+ <template data-el="for">
+ <li>
+ <strong>
+ <template data-el="div-1"><!-- item.name --></template>
+ </strong>
+ <span>
+ <template data-el="div-2"><!-- item.description --></template>
+ </span>
+ </li>
+ </template>
  </ul>
  <script>
-   (() => {
-     const state = {};
-     let props = {};
-     let context = null;
-     let nodesToDestroy = [];
-     let pendingUpdate = false;
- 
-     function destroyAnyNodes() {
-       // destroy current view template refs before rendering again
-       nodesToDestroy.forEach((el) => el.remove());
-       nodesToDestroy = [];
-     }
- 
-     // Function to update data bindings and loops
-     // call update() when you mutate state and need the updates to reflect
-     // in the dom
-     function update() {
-       if (pendingUpdate === true) {
-         return;
-       }
-       pendingUpdate = true;
- 
-       document.querySelectorAll("[data-el='for']").forEach((el) => {
-         let array = props.items;
-         renderLoop(el, array, "item");
-       });
- 
-       document.querySelectorAll("[data-el='div-1']").forEach((el) => {
-         const item = getScope(el, "item");
-         renderTextNode(el, item.name);
-       });
- 
-       document.querySelectorAll("[data-el='div-2']").forEach((el) => {
-         const item = getScope(el, "item");
-         renderTextNode(el, item.description);
-       });
- 
-       destroyAnyNodes();
- 
-       pendingUpdate = false;
-     }
- 
-     // Update with initial state on first load
-     update();
- 
-     // Helper text DOM nodes
-     function renderTextNode(el, text) {
-       const textNode = document.createTextNode(text);
-       if (el?.scope) {
-         textNode.scope = el.scope;
-       }
-       if (el?.context) {
-         child.context = el.context;
-       }
-       el.after(textNode);
-       nodesToDestroy.push(el.nextSibling);
-     }
- 
-     // Helper to render loops
-     function renderLoop(template, array, itemName, itemIndex, collectionName) {
-       const collection = [];
-       for (let [index, value] of array.entries()) {
-         const elementFragment = template.content.cloneNode(true);
-         const children = Array.from(elementFragment.childNodes);
-         const localScope = {};
-         let scope = localScope;
-         if (template?.scope) {
-           const getParent = {
-             get(target, prop, receiver) {
-               if (prop in target) {
-                 return target[prop];
-               }
-               if (prop in template.scope) {
-                 return template.scope[prop];
-               }
-               return target[prop];
-             },
-           };
-           scope = new Proxy(localScope, getParent);
-         }
-         children.forEach((child) => {
-           if (itemName !== undefined) {
-             scope[itemName] = value;
-           }
-           if (itemIndex !== undefined) {
-             scope[itemIndex] = index;
-           }
-           if (collectionName !== undefined) {
-             scope[collectionName] = array;
-           }
-           child.scope = scope;
-           if (template.context) {
-             child.context = template.context;
-           }
-           this.nodesToDestroy.push(child);
-           collection.unshift(child);
-         });
-         collection.forEach((child) => template.after(child));
-       }
-     }
- 
-     function getScope(el, name) {
-       do {
-         let value = el?.scope?.[name];
-         if (value !== undefined) {
-           return value;
-         }
-       } while ((el = el.parentNode));
-     }
-   })();
+ (() => {
+ const state = {};
+ let props = {};
+ let context = null;
+ let nodesToDestroy = [];
+ let pendingUpdate = false;
+ function destroyAnyNodes() {
+ // destroy current view template refs before rendering again
+ nodesToDestroy.forEach((el) => el.remove());
+ nodesToDestroy = [];
+ }
+ // Function to update data bindings and loops
+ // call update() when you mutate state and need the updates to reflect
+ // in the dom
+ function update() {
+ if (pendingUpdate === true) {
+ return;
+ }
+ pendingUpdate = true;
+ document.querySelectorAll("[data-el='for']").forEach((el) => {
+ let array = props.items;
+ renderLoop(el, array, "item");
+ });
+ document.querySelectorAll("[data-el='div-1']").forEach((el) => {
+ const item = getScope(el, "item");
+ renderTextNode(el, item.name);
+ });
+ document.querySelectorAll("[data-el='div-2']").forEach((el) => {
+ const item = getScope(el, "item");
+ renderTextNode(el, item.description);
+ });
+ destroyAnyNodes();
+ pendingUpdate = false;
+ }
+ // Update with initial state on first load
+ update();
+ // Helper text DOM nodes
+ function renderTextNode(el, text) {
+ const textNode = document.createTextNode(text);
+ if (el?.scope) {
+ textNode.scope = el.scope;
+ }
+ if (el?.context) {
+ child.context = el.context;
+ }
+ el.after(textNode);
+ nodesToDestroy.push(el.nextSibling);
+ }
+ // Helper to render loops
+ function renderLoop(template, array, itemName, itemIndex, collectionName) {
+ const collection = [];
+ for (let [index, value] of array.entries()) {
+ const elementFragment = template.content.cloneNode(true);
+ const children = Array.from(elementFragment.childNodes);
+ const localScope = {};
+ let scope = localScope;
+ if (template?.scope) {
+ const getParent = {
+ get(target, prop, receiver) {
+ if (prop in target) {
+ return target[prop];
+ }
+ if (prop in template.scope) {
+ return template.scope[prop];
+ }
+ return target[prop];
+ },
+ };
+ scope = new Proxy(localScope, getParent);
+ }
+ children.forEach((child) => {
+ if (itemName !== undefined) {
+ scope[itemName] = value;
+ }
+ if (itemIndex !== undefined) {
+ scope[itemIndex] = index;
+ }
+ if (collectionName !== undefined) {
+ scope[collectionName] = array;
+ }
+ child.scope = scope;
+ if (template.context) {
+ child.context = template.context;
+ }
+ this.nodesToDestroy.push(child);
+ collection.unshift(child);
+ });
+ collection.forEach((child) => template.after(child));
+ }
+ }
+ function getScope(el, name) {
+ do {
+ let value = el?.scope?.[name];
+ if (value !== undefined) {
+ return value;
+ }
+ } while ((el = el.parentNode));
+ }
+ })();
  </script>
- 
```

### list-react

Arguments: `list react`

at stdout (lines missing), line 17, length 270 expected, 269 got

stdout:

```diff
  ⋮
  }
  
  export default List;
- 
```

### list-solid

Arguments: `list solid`

at stdout (lines missing), line 22, length 390 expected, 389 got

stdout:

```diff
  ⋮
  }
  
  export default List;
- 
```

### list-svelte

Arguments: `list svelte`

at stdout, line 2, column 1, char 9: expected "⟨ ⟩ export let item…", got "⟨e⟩xport let items;"

stdout:

```diff
  <script>
-   export let items;
+ export let items;
  </script>
  
  <ul>
-   {#each items as item}
-     <li><strong>{item.name}</strong><span>{item.description}</span></li>
-   {/each}
+ {#each items as item}
+ <li><strong>{item.name}</strong><span>{item.description}</span></li>
+ {/each}
  </ul>
```

### list-vue

Arguments: `list vue`

at stdout, line 3, column 1, char 35: expected "⟨ ⟩ <ul>", got "⟨<⟩ul>"

stdout:

```diff
  Could not replace node.
  <template>
-   <ul>
-     <template :key="index" v-for="(item, index) in props.items">
-       <li>
-         <strong>{{ item.name }}</strong
-         ><span>{{ item.description }}</span>
-       </li>
-     </template>
-   </ul>
+ <ul>
+ <template :key="index" v-for="(item, index) in props.items">
+ <li>
+ <strong>{{ item.name }}</strong
+ ><span>{{ item.description }}</span>
+ </li>
  </template>
+ </ul>
+ </template>
  
  <script>
  export default defineComponent({
-   name: "list",
- 
-   props: ["items"],
+ name: "list",
+ props: ["items"],
  });
  </script>
```

### slots-html

Arguments: `slots html`

at stdout (lines missing), line 2, length 42 expected, 41 got

stdout:

```diff
  <div class="wrapper"><slot></slot></div>
- 
```

### slots-react

Arguments: `slots react`

at stdout (lines missing), line 8, length 141 expected, 140 got

stdout:

```diff
  ⋮
  }
  
  export default Slots;
- 
```

### slots-solid

Arguments: `slots solid`

at stdout (lines missing), line 6, length 104 expected, 103 got

stdout:

```diff
  ⋮
  }
  
  export default Slots;
- 
```

### slots-vue

Arguments: `slots vue`

at stdout, line 3, column 1, char 35: expected "⟨ ⟩ <div class=\"wra…", got "⟨<⟩div class=\"wrapp…"

stdout:

```diff
  Could not replace node.
  <template>
-   <div class="wrapper"><slot /></div>
+ <div class="wrapper"><slot /></div>
  </template>
  
  <script>
  export default defineComponent({
-   name: "slots",
- 
-   props: [],
+ name: "slots",
+ props: [],
  });
  </script>
```

### trap-001-button

Arguments: `button 'héllo wörld'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "helloWorld"
+ unbekanntes Ziel: héllo wörld (bekannt: react, svelte, vue, html, solid)
```

### trap-002-button

Arguments: `button '👍🏽 thumbs'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👍🏽Thumbs"
+ unbekanntes Ziel: 👍🏽 thumbs (bekannt: react, svelte, vue, html, solid)
```

### trap-003-button

Arguments: `button 日本語`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "日本語"
+ unbekanntes Ziel: 日本語 (bekannt: react, svelte, vue, html, solid)
```

### trap-004-button

Arguments: `button ''`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨f⟩ehlendes Ziel fü…"

stderr:

```diff
- no matching output target for ""
+ fehlendes Ziel für -t
```

### trap-005-button

Arguments: `button 'é'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "e"
+ unbekanntes Ziel: é (bekannt: react, svelte, vue, html, solid)
```

### trap-006-counter

Arguments: `counter 'héllo wörld'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "helloWorld"
+ unbekanntes Ziel: héllo wörld (bekannt: react, svelte, vue, html, solid)
```

### trap-007-counter

Arguments: `counter '👍🏽 thumbs'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👍🏽Thumbs"
+ unbekanntes Ziel: 👍🏽 thumbs (bekannt: react, svelte, vue, html, solid)
```

### trap-008-counter

Arguments: `counter 日本語`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "日本語"
+ unbekanntes Ziel: 日本語 (bekannt: react, svelte, vue, html, solid)
```

### trap-009-counter

Arguments: `counter ''`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨f⟩ehlendes Ziel fü…"

stderr:

```diff
- no matching output target for ""
+ fehlendes Ziel für -t
```

### trap-010-counter

Arguments: `counter 'é'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "e"
+ unbekanntes Ziel: é (bekannt: react, svelte, vue, html, solid)
```

### trap-011-form

Arguments: `form 'héllo wörld'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "helloWorld"
+ unbekanntes Ziel: héllo wörld (bekannt: react, svelte, vue, html, solid)
```

### trap-012-form

Arguments: `form '👍🏽 thumbs'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👍🏽Thumbs"
+ unbekanntes Ziel: 👍🏽 thumbs (bekannt: react, svelte, vue, html, solid)
```

### trap-013-form

Arguments: `form 日本語`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "日本語"
+ unbekanntes Ziel: 日本語 (bekannt: react, svelte, vue, html, solid)
```

### trap-014-form

Arguments: `form ''`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨f⟩ehlendes Ziel fü…"

stderr:

```diff
- no matching output target for ""
+ fehlendes Ziel für -t
```

### trap-015-form

Arguments: `form 'é'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "e"
+ unbekanntes Ziel: é (bekannt: react, svelte, vue, html, solid)
```

### trap-016-list

Arguments: `list 'héllo wörld'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "helloWorld"
+ unbekanntes Ziel: héllo wörld (bekannt: react, svelte, vue, html, solid)
```

### trap-017-list

Arguments: `list '👍🏽 thumbs'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👍🏽Thumbs"
+ unbekanntes Ziel: 👍🏽 thumbs (bekannt: react, svelte, vue, html, solid)
```

### trap-018-list

Arguments: `list 日本語`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "日本語"
+ unbekanntes Ziel: 日本語 (bekannt: react, svelte, vue, html, solid)
```

### trap-019-list

Arguments: `list ''`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨f⟩ehlendes Ziel fü…"

stderr:

```diff
- no matching output target for ""
+ fehlendes Ziel für -t
```

### trap-020-list

Arguments: `list 'é'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "e"
+ unbekanntes Ziel: é (bekannt: react, svelte, vue, html, solid)
```

### trap-021-slots

Arguments: `slots 'héllo wörld'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "helloWorld"
+ unbekanntes Ziel: héllo wörld (bekannt: react, svelte, vue, html, solid)
```

### trap-022-slots

Arguments: `slots '👍🏽 thumbs'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👍🏽Thumbs"
+ unbekanntes Ziel: 👍🏽 thumbs (bekannt: react, svelte, vue, html, solid)
```

### trap-023-slots

Arguments: `slots 日本語`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "日本語"
+ unbekanntes Ziel: 日本語 (bekannt: react, svelte, vue, html, solid)
```

### trap-024-slots

Arguments: `slots ''`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨f⟩ehlendes Ziel fü…"

stderr:

```diff
- no matching output target for ""
+ fehlendes Ziel für -t
```

### trap-025-slots

Arguments: `slots 'é'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "e"
+ unbekanntes Ziel: é (bekannt: react, svelte, vue, html, solid)
```

### trap-026-button

Arguments: `button İstanbul`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "istanbul"
+ unbekanntes Ziel: İstanbul (bekannt: react, svelte, vue, html, solid)
```

### trap-027-button

Arguments: `button straße`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "strasse"
+ unbekanntes Ziel: straße (bekannt: react, svelte, vue, html, solid)
```

### trap-028-button

Arguments: `button 'ılık ırmak'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "ilikIrmak"
+ unbekanntes Ziel: ılık ırmak (bekannt: react, svelte, vue, html, solid)
```

### trap-029-button

Arguments: `button '👨‍👩‍👧 family'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👨‍👩‍👧Family"
+ unbekanntes Ziel: 👨‍👩‍👧 family (bekannt: react, svelte, vue, html, solid)
```

### trap-030-button

Arguments: `button 'a b'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "aB"
+ unbekanntes Ziel: a b (bekannt: react, svelte, vue, html, solid)
```

### trap-031-counter

Arguments: `counter İstanbul`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "istanbul"
+ unbekanntes Ziel: İstanbul (bekannt: react, svelte, vue, html, solid)
```

### trap-032-counter

Arguments: `counter straße`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "strasse"
+ unbekanntes Ziel: straße (bekannt: react, svelte, vue, html, solid)
```

### trap-033-counter

Arguments: `counter 'ılık ırmak'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "ilikIrmak"
+ unbekanntes Ziel: ılık ırmak (bekannt: react, svelte, vue, html, solid)
```

### trap-034-counter

Arguments: `counter '👨‍👩‍👧 family'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👨‍👩‍👧Family"
+ unbekanntes Ziel: 👨‍👩‍👧 family (bekannt: react, svelte, vue, html, solid)
```

### trap-035-counter

Arguments: `counter 'a b'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "aB"
+ unbekanntes Ziel: a b (bekannt: react, svelte, vue, html, solid)
```

### trap-036-form

Arguments: `form İstanbul`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "istanbul"
+ unbekanntes Ziel: İstanbul (bekannt: react, svelte, vue, html, solid)
```

### trap-037-form

Arguments: `form straße`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "strasse"
+ unbekanntes Ziel: straße (bekannt: react, svelte, vue, html, solid)
```

### trap-038-form

Arguments: `form 'ılık ırmak'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "ilikIrmak"
+ unbekanntes Ziel: ılık ırmak (bekannt: react, svelte, vue, html, solid)
```

### trap-039-form

Arguments: `form '👨‍👩‍👧 family'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👨‍👩‍👧Family"
+ unbekanntes Ziel: 👨‍👩‍👧 family (bekannt: react, svelte, vue, html, solid)
```

### trap-040-form

Arguments: `form 'a b'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "aB"
+ unbekanntes Ziel: a b (bekannt: react, svelte, vue, html, solid)
```

### trap-041-list

Arguments: `list İstanbul`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "istanbul"
+ unbekanntes Ziel: İstanbul (bekannt: react, svelte, vue, html, solid)
```

### trap-042-list

Arguments: `list straße`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "strasse"
+ unbekanntes Ziel: straße (bekannt: react, svelte, vue, html, solid)
```

### trap-043-list

Arguments: `list 'ılık ırmak'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "ilikIrmak"
+ unbekanntes Ziel: ılık ırmak (bekannt: react, svelte, vue, html, solid)
```

### trap-044-list

Arguments: `list '👨‍👩‍👧 family'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👨‍👩‍👧Family"
+ unbekanntes Ziel: 👨‍👩‍👧 family (bekannt: react, svelte, vue, html, solid)
```

### trap-045-list

Arguments: `list 'a b'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "aB"
+ unbekanntes Ziel: a b (bekannt: react, svelte, vue, html, solid)
```

### trap-046-slots

Arguments: `slots İstanbul`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "istanbul"
+ unbekanntes Ziel: İstanbul (bekannt: react, svelte, vue, html, solid)
```

### trap-047-slots

Arguments: `slots straße`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "strasse"
+ unbekanntes Ziel: straße (bekannt: react, svelte, vue, html, solid)
```

### trap-048-slots

Arguments: `slots 'ılık ırmak'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "ilikIrmak"
+ unbekanntes Ziel: ılık ırmak (bekannt: react, svelte, vue, html, solid)
```

### trap-049-slots

Arguments: `slots '👨‍👩‍👧 family'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "👨‍👩‍👧Family"
+ unbekanntes Ziel: 👨‍👩‍👧 family (bekannt: react, svelte, vue, html, solid)
```

### trap-050-slots

Arguments: `slots 'a b'`

at status (1→2)

status:

```diff
expected exit code 1, got exit code 2
```

at stderr, line 1, column 1, char 0: expected "⟨n⟩o matching outpu…", got "⟨u⟩nbekanntes Ziel:…"

stderr:

```diff
- no matching output target for "aB"
+ unbekanntes Ziel: a b (bekannt: react, svelte, vue, html, solid)
```
