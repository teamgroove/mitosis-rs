import { useState, Show, For } from '@builder.io/mitosis';

export default function TagList(props: { title: string; items: string[] }) {
  const [selected, setSelected] = useState('');
  const [open, setOpen] = useState(true);

  return (
    <section>
      <h2>{props.title}</h2>
      <button onClick={() => setOpen(!open)}>{open ? 'Hide' : 'Show'}</button>
      <Show when={open}>
        <For each={props.items}>
          {(item) => (
            <button
              class={selected === item ? 'tag selected' : 'tag'}
              onClick={() => setSelected(item)}
            >
              {item}
            </button>
          )}
        </For>
        <p>Selected: {selected || 'none'}</p>
      </Show>
    </section>
  );
}
