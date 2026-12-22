import { useState, useDefaultProps } from '@builder.io/mitosis';

export default function PropsComputed(props) {
  useDefaultProps({
    prefix: 'Total',
    multiplier: 2,
  });
  const [count, setCount] = useState(1);
  const total = props.multiplier * count;

  return (
    <div>
      <p>{props.prefix}: {total}</p>
      <button onClick={() => setCount(count + 1)}>+</button>
    </div>
  );
}
