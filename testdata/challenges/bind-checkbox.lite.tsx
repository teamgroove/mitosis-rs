import { useState } from '@builder.io/mitosis';

export default function BindCheckbox(props) {
  const [checked, setChecked] = useState(false);

  return (
    <label>
      <input
        type="checkbox"
        checked={checked}
        onChange={(event) => setChecked(event.target.checked)}
      />
      <span>{checked ? 'on' : 'off'}</span>
    </label>
  );
}
