import { useStore } from '@builder.io/mitosis';

export default function Toggle(props: {
  enabled: boolean;
  label?: string;
  variant: 'primary' | 'secondary';
  onChange?: (next: boolean) => void;
  items: Array<number>;
  selected: string | undefined;
}) {
  const state = useStore({
    pressed: 0,
  });

  return (
    <button class={props.variant} onClick={() => props.onChange?.(!props.enabled)}>
      {props.label}
      {state.pressed}
    </button>
  );
}
