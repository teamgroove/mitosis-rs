import { onUpdate, useState } from '@builder.io/mitosis';

export default function UpdateEveryWay(props) {
  const [count, setCount] = useState(0);

  onUpdate(() => {
    console.log('every update', count);
  });

  onUpdate(() => {
    console.log('empty deps', count);
  }, []);

  onUpdate(() => {
    console.log('count changed', count);
  }, [count]);

  return (
    <div>
      <button onClick={() => setCount(count + 1)}>{count}</button>
    </div>
  );
}
