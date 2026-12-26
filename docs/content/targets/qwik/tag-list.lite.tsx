import { $, Fragment, component$, h, useStore } from "@builder.io/qwik";

export const TagList = component$((props) => {
  const state = useStore({ open: true, selected: "" });

  return (
    <section>
      <h2>{props.title}</h2>
      <button onClick$={$((event) => (state.open = !state.open))}>
      {state.open ? <>Hide</> : <>Show</>}
      </button>
      {state.open ? <>(props.items || []).map((item) => {
          return (
            <button
              class={state.selected === item ? "tag selected" : "tag"}
              onClick$={$((event) => (state.selected = item))}
            >
              {item}
            </button>
          );
        })<p>
          Selected: {state.selected || "none"}
        </p></> : null}
    </section>
  );
});

export default TagList;
