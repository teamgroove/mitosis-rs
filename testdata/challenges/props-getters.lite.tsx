import { useStore } from '@builder.io/mitosis';

export default function PropsGetters(props) {
  const state = useStore({
    first: 'Ada',
    last: 'Lovelace',
    get fullName() {
      return this.first + ' ' + this.last;
    },
    setFullName(value) {
      const parts = value.split(' ');
      this.first = parts[0];
      this.last = parts[1] || '';
    },
  });

  return (
    <div>
      <span>{state.fullName}</span>
      <button onClick={() => state.setFullName('Grace Hopper')}>
        Rename
      </button>
    </div>
  );
}
