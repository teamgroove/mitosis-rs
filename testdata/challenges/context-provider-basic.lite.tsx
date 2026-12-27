import { useContext } from '@builder.io/mitosis';
import Context from './simple.context.lite';

export default function ContextProviderBasic(props: { label: string }) {
  const theme = useContext(Context);

  return (
    <Context.Provider value={{ label: props.label }}>
      <div>{theme.label}</div>
    </Context.Provider>
  );
}
