import { onUnMount } from '@builder.io/mitosis';

export default function UnmountCleanup(props) {
  onUnMount(() => {
    window.removeEventListener('resize', props.onResize);
    clearTimeout(props.timer);
  });

  return <div>cleanup</div>;
}
