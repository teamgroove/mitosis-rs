import { For, useState } from '@builder.io/mitosis';

export default function FilteredList(props) {
  const [query, setQuery] = useState('');

  return (
    <div>
      <input value={query} onInput={(event) => setQuery(event.target.value)} />
      <ul>
        <For each={props.items.filter((item) => item.name.includes(query))}>
          {(item) => <li>{item.name}</li>}
        </For>
      </ul>
    </div>
  );
}
