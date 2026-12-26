import { For, Show, useState } from '@builder.io/mitosis';

export default function Counter(props) {
  const [count, setCount] = useState(0);
  const [items, setItems] = useState(['React', 'Svelte', 'Vue', 'Solid']);

  return (
    <div css={{ padding: '12px', border: '1px solid #cbd5e1', borderRadius: '10px' }}>
      <button onClick={() => setCount(count + 1)}>+1</button>
      <Show when={count > 0}>
        <span class="count">{count}</span>
      </Show>
      <ul>
        <For each={items}>
          {(item) => <li>{item}</li>}
        </For>
      </ul>
    </div>
  );
}
