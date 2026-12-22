import { useState } from '@builder.io/mitosis';

export default function BindInput(props) {
  const [text, setText] = useState('');

  return (
    <div>
      <input
        value={text}
        onChange={(event) => setText(event.target.value)}
      />
      <span>{text}</span>
    </div>
  );
}
