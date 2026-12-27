import { useStyle } from '@builder.io/mitosis';

export default function StyledCard(props) {
  useStyle(`
    .card {
      border: 1px solid black;
    }
  `);
  return <div css={{ color: props.color, padding: '4px' }}>Card</div>;
}
