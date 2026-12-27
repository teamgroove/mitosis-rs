import { useStore, useTarget } from '@builder.io/mitosis';

export default function TargetBox() {
  const state = useStore({
    get label() {
      const value = useTarget({
        react: 'React branch',
        vue: 'Vue branch',
        default: 'Default branch',
      });
      return value;
    },
  });

  return <div>{state.label}</div>;
}
