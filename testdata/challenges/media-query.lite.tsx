export default function MediaBox(props: { label?: string }) {
  return (
    <div
      css={{
        color: 'red',
        padding: '8px',
        '@media (max-width: 500px)': {
          color: 'blue',
          padding: '4px',
        },
      }}
    >
      {props.label}
    </div>
  );
}
