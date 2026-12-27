import { useStore } from '@builder.io/mitosis';

// Untyped props: the generated declaration must say `any` in its header instead
// of inventing a shape.
export default function Plain(props) {
  const state = useStore({
    count: 0,
  });

  return <div onClick={() => (state.count += 1)}>{props.anything}</div>;
}
