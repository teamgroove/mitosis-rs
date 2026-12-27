import { useStore } from '@builder.io/mitosis';

export default function Profile(props: {
  name: string;
  age?: number;
  active: boolean;
  level: 'basic' | 'pro';
  tags: string[];
  onSave: (value: string) => void;
  children?: any;
}) {
  const state = useStore({
    clicks: 0,
  });

  return (
    <section class={props.level} onClick={() => props.onSave(props.name)}>
      <h2>{props.name}</h2>
      <span>{props.age}</span>
      <b>{props.active}</b>
      <small>{props.tags.length}</small>
      {props.children}
    </section>
  );
}
