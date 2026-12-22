import { For, Show } from '@builder.io/mitosis';

export default function ShowForShow(props) {
  return (
    <Show when={props.visible}>
      <For each={props.groups}>
        {(group) => (
          <section>
            <Show when={group.items.length > 0}>
              <For each={group.items}>
                {(item) => <span>{item}</span>}
              </For>
            </Show>
          </section>
        )}
      </For>
    </Show>
  );
}
