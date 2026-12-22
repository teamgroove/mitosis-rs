export default function Button(props: { label: string }) {
  return (
    <button onClick={() => console.log("clicked")}>
      {props.label}
    </button>
  );
}
