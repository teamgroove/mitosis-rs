import { onMount, useMetadata } from '@builder.io/mitosis';

useMetadata({
  qwik: {
    component: {
      isRoot: true,
    },
  },
  tagName: 'x-meta-card',
  rsc: {
    componentType: 'server',
  },
  team: 'marketing',
});

export default function MetaCard(props) {
  useMetadata({ variant: 'compact' });

  onMount(() => {
    console.log('mounted', props.title);
  });

  return <div>{props.title}</div>;
}
