import { forwardRef } from '@builder.io/mitosis';

export default forwardRef(function ForwardInput(props, ref) {
  return <input ref={ref} value={props.value} />;
});
