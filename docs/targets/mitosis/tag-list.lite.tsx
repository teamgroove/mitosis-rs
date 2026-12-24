import { useStore, Show, For } from "../..";

export default function TagList(props) {
  const state = useStore({ open: true, selected: "" });

  return (
    <section>
      <h2>{props.title}</h2>
      <button onClick={(event) => (state.open = !state.open)}>
        <Show when={state.open} else={<>Show</>}>
          Hide
        </Show>
      </button>
      <Show when={state.open}>
        <For each={props.items}>
          {(item, index) => (
            <button
              class={state.selected === item ? "tag selected" : "tag"}
              onClick={(event) => (state.selected = item)}
            >
              {item}
            </button>
          )}
        </For>
        <p>
          Selected:{state.selected || "none"}
        </p>
      </Show>
    </section>
  );
}
