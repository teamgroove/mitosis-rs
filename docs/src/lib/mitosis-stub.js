// Stand-in for "@builder.io/mitosis" inside the docs site.
//
// Nothing in this site runs the JavaScript Mitosis runtime: the islands under
// src/generated/ are produced ahead of time by scripts/generate-islands.mjs, and the
// playground compiles with the Rust core (WASM). The import exists only inside the
// source *fixture* src/islands/counter.lite.tsx, which Vite's dependency scanner crawls
// as an entry point even though nothing bundles it - so without this alias every dev
// start logged "imported but could not be resolved".
//
// Calling anything here is a mistake, so every export throws instead of returning a
// silent no-op that would look like it works.
const stub = (name) => () => {
  throw new Error(
    `@builder.io/mitosis is stubbed in the docs site (${name} was called). ` +
      'The islands are compiled ahead of time; do not import the runtime here.',
  );
};

export const useState = stub('useState');
export const useStore = stub('useStore');
export const For = stub('For');
export const Show = stub('Show');
export const onMount = stub('onMount');
export const onUpdate = stub('onUpdate');

export default {
  useState,
  useStore,
  For,
  Show,
  onMount,
  onUpdate,
};
