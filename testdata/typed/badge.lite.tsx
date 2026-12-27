import { useMetadata } from '@builder.io/mitosis';

// Prop surface declared by metadata instead of a TypeScript annotation.
export default function Badge(props) {
  useMetadata({
    props: {
      label: 'string',
      count: 'number',
      tone: 'boolean',
      onPress: 'event',
      children: 'node',
    },
  });

  return <span onClick={() => props.onPress()}>{props.label}</span>;
}
