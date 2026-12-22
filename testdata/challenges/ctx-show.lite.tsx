import { setContext, useContext, Show } from '@builder.io/mitosis';
import { ThemeContext } from './theme';

export default function ThemeNotice(props: { children?: any }) {
  setContext(ThemeContext, { label: 'Visible', visible: true });
  const theme = useContext(ThemeContext);

  return (
    <div>
      <Show when={theme.visible}>
        <span>{theme.label}</span>
      </Show>
      {props.children}
    </div>
  );
}
