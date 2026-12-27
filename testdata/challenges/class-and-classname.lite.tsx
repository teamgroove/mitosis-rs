import { useState } from '@builder.io/mitosis';

export default function ClassAndClassName(props) {
  const [active, setActive] = useState(false);
  return (
    <div>
      <div class="static-a" className="static-b">
        static plus static
      </div>
      <div class="card" className={active ? 'card--active' : ''}>
        static plus dynamic
      </div>
      <div className={active ? 'card--active' : ''} class="card">
        dynamic plus static
      </div>
      <div className={props.extraClass} className={active ? 'card--active' : ''}>
        dynamic plus dynamic
      </div>
    </div>
  );
}
