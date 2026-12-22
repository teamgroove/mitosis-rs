import { setContext, useContext } from '@builder.io/mitosis';
import { ThemeContext } from './theme';

export default function ThemeBox(props: { children?: any }) {
  setContext(ThemeContext, { color: 'red' });
  const theme = useContext(ThemeContext);

  return (
    <div>
      <span>{theme.color}</span>
      {props.children}
    </div>
  );
}
