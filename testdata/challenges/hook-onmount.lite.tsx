import { onMount } from '@builder.io/mitosis';

export default function MountEffect(props) {
  onMount(() => {
    document.title = props.title;
    window.addEventListener('resize', props.onResize);
  });

  return <div>{props.title}</div>;
}
