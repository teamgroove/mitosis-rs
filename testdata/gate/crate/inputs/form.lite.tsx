import { useState } from '@builder.io/mitosis';

export default function Form(props) {
  const [value, setValue] = useState('');

  return (
    <form>
      <input
        value={value}
        onChange={(event) => setValue(event.target.value)}
      />
    </form>
  );
}
