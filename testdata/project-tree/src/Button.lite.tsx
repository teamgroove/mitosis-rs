export default function Button(props) {
  return (
    <button type="button" onClick={() => props.onClick && props.onClick()}>
      {props.label}
    </button>
  );
}
