import { useRef, useStore } from '@builder.io/mitosis';

export default function UseRefInput(props) {
  const inputRef = useRef<HTMLInputElement>(null);
  const state = useStore({
    label: 'Hello',
    focus() {
      inputRef.current?.focus();
    },
    get currentValue() {
      return inputRef.current ? inputRef.current.value : '';
    },
  });

  return (
    <div>
      <input
        ref={inputRef}
        onBlur={() => state.focus()}
        onChange={(event) => (state.label = event.target.value)}
      />
      <span>{state.currentValue}</span>
    </div>
  );
}
