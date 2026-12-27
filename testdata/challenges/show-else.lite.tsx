import { Show } from '@builder.io/mitosis';

export default function ShowElse(props) {
  return (
    <div>
      <Show when={props.ok} else={<span>No</span>}>
        <div>Yes</div>
      </Show>
    </div>
  );
}
