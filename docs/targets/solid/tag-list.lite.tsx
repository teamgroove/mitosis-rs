/** @jsxImportSource solid-js */
import { Show, For, createSignal, createMemo } from "solid-js";

function TagList(props) {
  const [open, setOpen] = createSignal(true);

  const [selected, setSelected] = createSignal("");

  return (
    <section>
      <h2>{props.title}</h2>
      <button onClick={(event) => setOpen(!open())}>
        <Show fallback={<>Show</>} when={open()}>
          Hide
        </Show>
      </button>
      <Show when={open()}>
        <For each={props.items}>
          {(item, _index) => {
            const index = _index();
            return (
              <button class={selected() === item ? 'tag selected' : 'tag'} onClick={(event) => setSelected(item)}>
                {item}
              </button>
            );
          }}
        </For>
        <p>
          Selected:{selected() || 'none'}
        </p>
      </Show>
    </section>
  );
}

export default TagList;
