import { createContext } from '@builder.io/mitosis';

export default createContext({
  foo: 'bar',
  get fooUpperCase(): string {
    return this.foo.toUpperCase();
  },
  someMethod(prefix: string): string {
    return prefix + this.fooUpperCase.toLowerCase();
  },
  label(): string {
    return "it's fine";
  },
  content: null,
  context: {} as any,
  state: {},
});
