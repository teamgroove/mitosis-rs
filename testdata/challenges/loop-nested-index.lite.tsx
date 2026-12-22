import { For } from '@builder.io/mitosis';

export default function NestedIndex(props) {
  return (
    <div>
      <For each={props.groups}>
        {(group, groupIndex) => (
          <section>
            <h2>{groupIndex}: {group.name}</h2>
            <ul>
              <For each={group.items}>
                {(item, itemIndex) => (
                  <li>{groupIndex}.{itemIndex} {item}</li>
                )}
              </For>
            </ul>
          </section>
        )}
      </For>
    </div>
  );
}
