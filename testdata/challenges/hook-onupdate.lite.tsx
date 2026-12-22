import { onUpdate, useState } from '@builder.io/mitosis';

export default function UpdateOnState(props) {
  const [count, setCount] = useState(0);
  const [label, setLabel] = useState('idle');

  onUpdate(() => {
    if (count > 0) {
      setLabel('counted: ' + count);
    }
  }, [count]);

  return (
    <div>
      <button onClick={() => setCount(count + 1)}>{label}</button>
    </div>
  );
}
