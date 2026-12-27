import { Slot } from '@builder.io/mitosis';

export default function Card(props) {
  return (
    <div className="card">
      <Slot name="title">Default title</Slot>
      <Slot>Default body</Slot>
    </div>
  );
}
