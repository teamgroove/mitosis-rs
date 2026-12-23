// Compiles a Mitosis component (.lite.tsx) through the repo's WebAssembly
// component, using the jco-generated Node binding.
//
//   node compile.mjs <input> -t <target> [-o <outdir>]
//
// Example: node compile.mjs ../../../testdata/components/counter.lite.tsx -t svelte
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../..');

const USAGE = 'usage: node compile.mjs <input> -t <target> [-o <outdir>]';

const EXTENSIONS = {
  react: '.jsx',
  solid: '.jsx',
  svelte: '.svelte',
  vue: '.vue',
  html: '.html',
};

function outputExtension(target) {
  return EXTENSIONS[target] ?? '.js';
}

function outputStem(file) {
  const name = basename(file);
  for (const suffix of ['.lite.tsx', '.lite.ts', '.tsx', '.jsx', '.ts', '.js']) {
    if (name.length > suffix.length && name.endsWith(suffix)) {
      return name.slice(0, -suffix.length);
    }
  }
  return name;
}

function usageError(message) {
  if (message) console.error(message);
  console.error(USAGE);
  process.exit(1);
}

function parseArgs(args) {
  const opts = { input: undefined, target: undefined, outDir: undefined };
  let positionalOnly = false;

  const setInput = (value) => {
    if (opts.input !== undefined) usageError(`unexpected argument: ${value}`);
    opts.input = value;
  };

  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (positionalOnly) {
      setInput(arg);
    } else if (arg === '--') {
      positionalOnly = true;
    } else if (arg === '-h' || arg === '--help') {
      console.log(USAGE);
      process.exit(0);
    } else if (arg === '-t' || arg === '--target' || arg === '--to') {
      if (i + 1 >= args.length) usageError(`missing value for ${arg}`);
      opts.target = args[++i];
    } else if (arg.startsWith('--target=')) {
      opts.target = arg.slice('--target='.length);
    } else if (arg.startsWith('--to=')) {
      opts.target = arg.slice('--to='.length);
    } else if (arg.startsWith('-t=')) {
      opts.target = arg.slice('-t='.length);
    } else if (arg === '-o' || arg === '--out-dir') {
      if (i + 1 >= args.length) usageError(`missing value for ${arg}`);
      opts.outDir = args[++i];
    } else if (arg.startsWith('--out-dir=')) {
      opts.outDir = arg.slice('--out-dir='.length);
    } else if (arg.startsWith('-o=')) {
      opts.outDir = arg.slice('-o='.length);
    } else if (arg.startsWith('-') && arg !== '-') {
      usageError(`unknown option: ${arg}`);
    } else {
      setInput(arg);
    }
  }

  if (opts.input === undefined) usageError('missing input file');
  if (!opts.target) usageError('missing target');
  if (opts.outDir === '') usageError('empty outdir');
  return opts;
}

const { input: file, target, outDir } = parseArgs(process.argv.slice(2));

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
  if (outDir) {
    mkdirSync(outDir, { recursive: true });
    const outPath = join(outDir, `${outputStem(file)}${outputExtension(target)}`);
    writeFileSync(outPath, code);
  } else {
    process.stdout.write(code);
  }
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(1);
}
