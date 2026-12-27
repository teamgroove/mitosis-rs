import { For, Fragment } from '@builder.io/mitosis';

export default function FragmentKeyed(props) {
  return (
    <ul>
      <For each={props.items}>
        {(option) => (
          <Fragment key={`key-${option}`}>
            <span>{option}</span>
          </Fragment>
        )}
      </For>
    </ul>
  );
}
