import { For } from '@builder.io/mitosis';

export default function List(props) {
  return (
    <ul>
      <For each={props.items} key={(item) => item.id}>
        {(item) => (
          <li>
            <strong>{item.name}</strong>
            <span>{item.description}</span>
          </li>
        )}
      </For>
    </ul>
  );
}
