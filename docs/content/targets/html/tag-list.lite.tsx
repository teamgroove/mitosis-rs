<section>
  <h2>
    <template data-bind="div-1"></template>
  </h2>
  <button data-bind="button-1"><template data-bind="show">Hide</template></button>
  <template data-bind="show-2">
    <template data-bind="for">
      <button data-bind="button-2">
        <template data-bind="div-2"></template>
      </button>
    </template>
    <p>
      Selected: 
      <template data-bind="div-3"></template>
    </p>
  </template>
</section>
<script>
  (() => {
    const state = { open: true, selected: "" };
    let props = {};
    let context = null;
    let nodesToDestroy = [];
    let pendingUpdate = false;

    function destroyAnyNodes() {
      // destroy current view template refs before rendering again
      nodesToDestroy.forEach((el) => el.remove());
      nodesToDestroy = [];
    }

    // Function to update data bindings and loops
    // call update() when you mutate state and need the updates to reflect
    // in the dom
    function update() {
      if (pendingUpdate === true) {
        return;
      }
      pendingUpdate = true;

      destroyAnyNodes();

      document.querySelectorAll("[data-bind='div-1']").forEach((el) => {
        renderTextNode(el, props.title);
      });

      document.querySelectorAll("[data-bind='button-1']").forEach((el) => {
        el.removeEventListener("click", onButton1Click);
        el.addEventListener("click", onButton1Click);
      });

      document.querySelectorAll("[data-bind='show']").forEach((el) => {
        const whenCondition = state.open;
        if (whenCondition) {
          showContent(el);
        }
      });

      document.querySelectorAll("[data-bind='show-2']").forEach((el) => {
        const whenCondition = state.open;
        if (whenCondition) {
          showContent(el);
        }
      });

      document.querySelectorAll("[data-bind='for']").forEach((el) => {
        let array = props.items;
        renderLoop(el, array, "item");
      });

      document.querySelectorAll("[data-bind='button-2']").forEach((el) => {
        const item = getScope(el, "item");
        el.class = state.selected === item ? 'tag selected' : 'tag';

        el.removeEventListener("click", onButton2Click);
        el.addEventListener("click", onButton2Click);
      });

      document.querySelectorAll("[data-bind='div-2']").forEach((el) => {
        const item = getScope(el, "item");
        renderTextNode(el, item);
      });

      document.querySelectorAll("[data-bind='div-3']").forEach((el) => {
        renderTextNode(el, state.selected || "none");
      });

      pendingUpdate = false;
    }

    // Event handler for 'click' event on button-1
    function onButton1Click(event) {
      state.open = !state.open;
      update();
    }

    // Event handler for 'click' event on button-2
    function onButton2Click(event) {
      const item = getScope(event.currentTarget, "item");
      state.selected = item;
      update();
    }

    // Update with initial state on first load
    update();

    function showContent(el) {
      // https://developer.mozilla.org/en-US/docs/Web/API/HTMLTemplateElement/content
      // grabs the content of a node that is between <template> tags
      // iterates through child nodes to register all content including text elements
      // attaches the content after the template

      const elementFragment = el.content.cloneNode(true);
      const children = Array.from(elementFragment.childNodes);
      children.forEach((child) => {
        if (el?.scope) {
          child.scope = el.scope;
        }
        if (el?.context) {
          child.context = el.context;
        }
        nodesToDestroy.push(child);
      });
      el.after(elementFragment);
    }

    // Helper text DOM nodes
    function renderTextNode(el, text) {
      const textNode = document.createTextNode(text);
      if (el?.scope) {
        textNode.scope = el.scope;
      }
      if (el?.context) {
        textNode.context = el.context;
      }
      el.after(textNode);
      nodesToDestroy.push(el.nextSibling);
    }

    // Helper to render loops
    function renderLoop(template, array, itemName, itemIndex, collectionName) {
      const collection = [];
      for (let [index, value] of array.entries()) {
        const elementFragment = template.content.cloneNode(true);
        const children = Array.from(elementFragment.childNodes);
        const localScope = {};
        let scope = localScope;
        if (template?.scope) {
          const getParent = {
            get(target, prop, receiver) {
              if (prop in target) {
                return target[prop];
              }
              if (prop in template.scope) {
                return template.scope[prop];
              }
              return target[prop];
            },
          };
          scope = new Proxy(localScope, getParent);
        }
        children.forEach((child) => {
          if (itemName !== undefined) {
            scope[itemName] = value;
          }
          if (itemIndex !== undefined) {
            scope[itemIndex] = index;
          }
          if (collectionName !== undefined) {
            scope[collectionName] = array;
          }
          child.scope = scope;
          if (template.context) {
            child.context = template.context;
          }
          nodesToDestroy.push(child);
          collection.unshift(child);
        });
      }
      collection.forEach((child) => template.after(child));
    }

    function getScope(el, name) {
      do {
        let value = el?.scope?.[name];
        if (value !== undefined) {
          return value;
        }
      } while ((el = el.parentNode));
    }
  })();
</script>
