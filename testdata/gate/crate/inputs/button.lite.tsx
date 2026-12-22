export default function Button(props) {
  return (
    <button onClick={(event) => props.onClick && props.onClick(event)}>
      {props.label}
    </button>
  );
}
