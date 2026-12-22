import { setContext, useContext } from '@builder.io/mitosis';

export default function ThemeBox(props: { children?: any }) {
  setContext({ color: 'red', spacing: 8 });
  const theme = useContext('ThemeBox');

  return (
    <div css={{ padding: '8px' }}>
      <span>{theme.color}</span>
      <span>{theme.spacing}</span>
      {props.children}
    </div>
  );
}
