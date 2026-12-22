import { useState, Show, For } from '@builder.io/mitosis';

export default function Counter(props) {
  const [count, setCount] = useState(0);
  const [items, setItems] = useState(['a', 'b']);

  return (
    <div css={{ color: 'red', padding: '8px' }}>
      <button onClick={() => setCount(count + 1)}>+</button>
      <Show when={count > 0}>
        <span>{count}</span>
      </Show>
      <For each={items}>
        {(item) => <p>{item}</p>}
      </For>
    </div>
  );
}
