export default function MediaDynamic(props: { cls?: string; color?: string }) {
  return (
    <div
      class={props.cls}
      css={{
        color: props.color,
        padding: '8px',
        '@media (max-width: 500px)': {
          color: 'blue',
          padding: '4px',
        },
      }}
    >
      <span css={{ color: props.color }}>Label</span>
    </div>
  );
}
