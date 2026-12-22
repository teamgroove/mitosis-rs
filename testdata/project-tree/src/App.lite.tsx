import { useState, For } from '@builder.io/mitosis';
import Header from './Header.lite';
import Button from './Button.lite.tsx';
import Badge from './ui/Badge';

export default function App(props) {
  const [labels, setLabels] = useState(['One', 'Two']);

  return (
    <div>
      <Header title="Project Tree" />
      <ul>
        <For each={labels}>{(label) => <li><Button label={label} /></li>}</For>
      </ul>
      <Badge text="ready" />
    </div>
  );
}
