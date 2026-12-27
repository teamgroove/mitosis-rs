import { useStore } from '@builder.io/mitosis';

export default function Card(props: {
  title: string;
  count?: number;
  tags: string[];
  meta: { a: number; b: boolean };
  status: 'on' | 'off';
  onSelect: (id: string) => void;
  children?: any;
}) {
  const state = useStore({
    label: 'card',
  });

  return (
    <div class={props.status} onClick={() => props.onSelect(state.label)}>
      <h2>{props.title}</h2>
      <p>{props.count}</p>
      <span>{props.meta.a}</span>
      <ul>
        {props.tags.map((tag) => (
          <li>{tag}</li>
        ))}
      </ul>
      {props.children}
    </div>
  );
}
