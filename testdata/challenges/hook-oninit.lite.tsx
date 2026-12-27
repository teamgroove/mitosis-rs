import { onInit } from '@builder.io/mitosis';

export default function InitEffect(props) {
  onInit(() => {
    console.log('init', props.title);
  });

  return <div>{props.title}</div>;
}
