import { useDefaultProps } from '@builder.io/mitosis';

export default function PropsDefaults(props) {
  useDefaultProps({
    title: 'Hello',
    count: 3,
    active: true,
    label: 'Submit',
  });

  return (
    <div>
      <h1>{props.title}</h1>
      <span>{props.count}</span>
      <span>{props.active ? 'yes' : 'no'}</span>
      <button>{props.label}</button>
    </div>
  );
}
