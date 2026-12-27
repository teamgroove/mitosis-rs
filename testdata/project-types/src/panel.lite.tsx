export default function Panel(props: {
  heading: string;
  collapsed?: boolean;
  rows: string[];
  onToggle: () => void;
  align: 'start' | 'center';
}) {
  return (
    <section class={props.align} onClick={() => props.onToggle()}>
      <h1>{props.heading}</h1>
      <p>{props.collapsed}</p>
      <p>{props.rows.length}</p>
    </section>
  );
}
