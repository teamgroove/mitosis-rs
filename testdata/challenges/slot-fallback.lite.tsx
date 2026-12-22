import { Slot } from '@builder.io/mitosis';

export default function Card(props) {
  return (
    <div className="card">
      <Slot name="title">
        <h3>Default title</h3>
      </Slot>
      <Slot>
        <p>Default body</p>
      </Slot>
    </div>
  );
}
