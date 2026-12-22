import { For } from '@builder.io/mitosis';

export default function PropsCallback(props) {
  return (
    <ul>
      <For each={props.items}>
        {(item) => (
          <li>
            <button onClick={() => props.onSelect(item)}>{item.label}</button>
          </li>
        )}
      </For>
    </ul>
  );
}
