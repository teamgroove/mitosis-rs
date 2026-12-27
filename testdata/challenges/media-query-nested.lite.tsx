export default function MediaNested(props: { cls?: string; color?: string }) {
  return (
    <div
      class={props.cls}
      css={{
        padding: '8px',
        '@media (max-width: 500px)': {
          padding: '4px',
        },
      }}
    >
      <span css={{ color: props.color, fontWeight: 'bold' }}>Label</span>
    </div>
  );
}
