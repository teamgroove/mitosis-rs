import { For } from '@builder.io/mitosis';

export default function IndexKeyText(props) {
  return (
    <ol>
      <For each={props.items} key={(item, index) => item + '-' + index}>
        {(item, index) => (
          <li key={index}>
            #{index}: {item.label}
          </li>
        )}
      </For>
    </ol>
  );
}
