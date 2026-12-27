// No props declaration: the sidecar must say `any` in its header.
export default function Note(props) {
  return <p>{props.text}</p>;
}
