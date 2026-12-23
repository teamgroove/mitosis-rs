// Compiles a Mitosis component (.lite.tsx) through the repo's WebAssembly
// component, using the jco-generated Node binding.
//
//   node compile.mjs <file> <target>
//
// Example: node compile.mjs ../../../testdata/components/counter.lite.tsx svelte
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../..');

const [file, target] = process.argv.slice(2);
if (!file || !target) {
  console.error('usage: node compile.mjs <file> <target>');
  process.exit(1);
}

// Preferably the freshly built component; otherwise the component checked in
// with the Python adapter (same repo build artifact).
const targetDir = process.env.CARGO_TARGET_DIR ?? join(root, 'target');
const candidates = [
  process.env.MITOSIS_WASM,
  join(targetDir, 'wasm32-wasip2/release/mitosis_rs_component.wasm'),
  join(root, 'target/wasm32-wasip2/release/mitosis_rs_component.wasm'),
  join(root, 'adapters/python/mitosis_rs/mitosis_rs_component.wasm'),
].filter(Boolean);
const wasm = candidates.find((p) => existsSync(p));
if (!wasm) {
  console.error('component not found; build it with:\n' +
    '  cargo build --release --target wasm32-wasip2 -p mitosis-rs-component');
  process.exit(1);
}

const out = join(here, 'out');
const binding = join(out, 'mitosis_rs_component.js');
if (!existsSync(binding)) {
  mkdirSync(out, { recursive: true });
  execFileSync(join(here, 'node_modules/.bin/jco'), ['transpile', wasm, '-o', out], {
    stdio: 'inherit',
  });
}

const sourcePath = resolve(process.cwd(), file);
const source = readFileSync(sourcePath, 'utf8');
const { compile: compiler } = await import(pathToFileURL(binding).href);

try {
  const code = compiler.compile(source, file, target);
  process.stdout.write(code);
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
}
