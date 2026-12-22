import { setContext, useContext } from '@builder.io/mitosis';
import { ThemeContext } from './theme';

export default function ThemeCard(props: { children?: any }) {
  setContext(ThemeContext, { color: 'red', spacing: 8, label: 'Card' });
  const theme = useContext(ThemeContext);

  return (
    <div data-size={theme.spacing * 2}>
      <span>{theme.label + ': ' + theme.color}</span>
      {props.children}
    </div>
  );
}
