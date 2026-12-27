import { useDefaultProps } from '@builder.io/mitosis';

export default function Defaults(props: {
  title: string;
  count?: number;
  active?: boolean;
}) {
  useDefaultProps({
    count: 2,
    active: true,
  });

  return (
    <section>
      <h2>{props.title}</h2>
      <span>{props.count}</span>
      <b>{props.active}</b>
    </section>
  );
}
