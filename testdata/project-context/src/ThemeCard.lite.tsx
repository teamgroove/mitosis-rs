import { setContext, useContext } from '@builder.io/mitosis';
import ThemeContext from './theme.context.lite';

export default function ThemeCard(props: { content: string }) {
  const theme = useContext(ThemeContext);
  setContext(ThemeContext, { foo: 'baz', content: () => props.content });
  return <div>{theme.foo}</div>;
}
