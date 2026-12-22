import { Slot } from '@builder.io/mitosis';

export default function Card(props) {
  return (
    <div className="card">
      <header>
        <Slot name="header" />
      </header>
      <main>
        <Slot />
      </main>
    </div>
  );
}
