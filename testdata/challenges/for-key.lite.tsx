import { For } from '@builder.io/mitosis';

export default function KeyedList(props) {
  return (
    <ul>
      <For each={props.items} key={(item) => item.id}>
        {(item) => <li>{item.name}</li>}
      </For>
    </ul>
  );
}
