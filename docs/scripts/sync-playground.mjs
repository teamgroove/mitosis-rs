#!/usr/bin/env node
// Builds the browser playground bundle into public/playground/:
//   1. cargo build --release --target wasm32-wasip2 -p mitosis-rs-component
//   2. npx @bytecodealliance/jco transpile <component.wasm> -o public/playground/compiler
//   3. copy the preview2-shim browser/common builds beside the jco output
//
// The artifact is ignored by git. The docs page imports it inline from
// /playground/compiler/. If cargo or npx is unavailable (or the build fails),
// a short static notice is written to public/playground/index.html so the
// failure is visible instead of silently shipping a missing compiler.
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const siteRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repoRoot = resolve(siteRoot, '..');
const outDir = join(siteRoot, 'public/playground');
const compilerDir = join(outDir, 'compiler');
const wasmTarget = 'wasm32-wasip2';
const targetDir = process.env.CARGO_TARGET_DIR
  ? resolve(repoRoot, process.env.CARGO_TARGET_DIR)
  : join(repoRoot, 'target');
const componentPath = join(targetDir, wasmTarget, 'release', 'mitosis_rs_component.wasm');
const adaptersJs = join(repoRoot, 'adapters/js');
const shimDist = join(adaptersJs, 'node_modules/@bytecodealliance/preview2-shim/dist');

function hasCommand(command) {
  const result = spawnSync(command, ['--version'], { stdio: 'ignore' });
  return result.status === 0;
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { cwd: repoRoot, stdio: 'inherit', ...options });
  if (result.error) return { ok: false, error: result.error.message };
  return { ok: result.status === 0, status: result.status };
}

function walk(dir) {
  let sum = 0;
  let files = 0;
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    const st = statSync(p);
    if (st.isDirectory()) {
      const sub = walk(p);
      sum += sub.sum;
      files += sub.files;
    } else {
      sum += st.size;
      files += 1;
    }
  }
  return { sum, files };
}

function sizeOf(path) {
  return existsSync(path) ? statSync(path).size : 0;
}

const mib = (bytes) => `${(bytes / 1024 / 1024).toFixed(2)} MiB`;
const kib = (bytes) => `${(bytes / 1024).toFixed(1)} KiB`;

function writeNotice(reason) {
  rmSync(outDir, { recursive: true, force: true });
  mkdirSync(outDir, { recursive: true });
  writeFileSync(
    join(outDir, 'index.html'),
    `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Playground not built</title>
    <style>
      :root { color-scheme: light dark; }
      body { margin: 0; padding: 24px; font: 15px/1.55 ui-sans-serif, system-ui, sans-serif; }
      main { max-width: 38rem; }
      code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }
      pre { padding: 12px; overflow: auto; border: 1px solid color-mix(in srgb, currentColor 20%, transparent); border-radius: 8px; }
    </style>
  </head>
  <body>
    <main>
      <h1>Playground not built</h1>
      <p>
        The browser playground was not generated for this build because a build tool is missing:
        <code>${reason.replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c])}</code>
      </p>
      <p>Build it locally with:</p>
      <pre><code>cd site &amp;&amp; npm run build</code></pre>
      <p>
        The build needs <code>cargo</code> (with the <code>${wasmTarget}</code> target) and
        <code>npx</code> (for <code>@bytecodealliance/jco</code>).
      </p>
    </main>
  </body>
</html>
`,
  );
}

function skip(reason) {
  console.warn(`sync-playground: skipped — ${reason}`);
  writeNotice(reason);
  console.warn('sync-playground: wrote static notice to public/playground/index.html');
  process.exit(0);
}

if (!hasCommand('cargo')) {
  skip('cargo is not available on PATH');
}
if (!hasCommand('npx')) {
  skip('npx is not available on PATH');
}

console.log(`sync-playground: building ${relative(repoRoot, componentPath)}`);
const build = run('cargo', ['build', '--release', '--target', wasmTarget, '-p', 'mitosis-rs-component']);
if (!build.ok) {
  console.warn(`sync-playground: cargo build failed (${build.error ?? `exit ${build.status}`})`);
  writeNotice('the cargo build for mitosis-rs-component failed');
  process.exit(0);
}
if (!existsSync(componentPath)) {
  console.warn(`sync-playground: component missing after build: ${componentPath}`);
  writeNotice(`missing component at ${relative(repoRoot, componentPath)}`);
  process.exit(0);
}

if (!existsSync(join(shimDist, 'browser')) || !existsSync(join(shimDist, 'common'))) {
  if (!existsSync(join(adaptersJs, 'node_modules'))) {
    console.log('sync-playground: installing existing adapters/js dependency @bytecodealliance/preview2-shim');
    const installArgs = existsSync(join(adaptersJs, 'package-lock.json'))
      ? ['ci', '--prefix', adaptersJs, '--no-audit', '--no-fund']
      : ['install', '--prefix', adaptersJs, '--no-audit', '--no-fund'];
    const install = run('npm', installArgs, { cwd: repoRoot });
    if (!install.ok) {
      console.warn('sync-playground: could not install preview2-shim for adapters/js');
      writeNotice('@bytecodealliance/preview2-shim browser builds are missing');
      process.exit(0);
    }
  }
}
if (!existsSync(join(shimDist, 'browser')) || !existsSync(join(shimDist, 'common'))) {
  console.warn(`sync-playground: missing preview2-shim dist at ${shimDist}`);
  writeNotice('@bytecodealliance/preview2-shim browser builds are missing');
  process.exit(0);
}

// Rebuilding means rm -rf + jco transpile into the same path the running dev server
// serves; during that window every request for the compiler is a 404 and the browser
// caches the failure for the life of the document. If the published artifact is already
// newer than the component it was built from, leave it alone.
const publishedWasm = join(compilerDir, 'mitosis_rs_component.core.wasm');
const publishedJs = join(compilerDir, 'mitosis_rs_component.js');
if (
  existsSync(publishedWasm) &&
  existsSync(publishedJs) &&
  statSync(publishedWasm).mtimeMs >= statSync(componentPath).mtimeMs
) {
  const stats = walk(outDir);
  console.log(
    `sync-playground: up to date (${stats.files} files, ${mib(stats.sum)}) — keeping ${relative(repoRoot, outDir)}`,
  );
  process.exit(0);
}

rmSync(outDir, { recursive: true, force: true });
mkdirSync(compilerDir, { recursive: true });

const transpile = run('npx', [
  '--yes',
  '@bytecodealliance/jco',
  'transpile',
  componentPath,
  '-o',
  compilerDir,
]);
if (!transpile.ok) {
  console.warn(`sync-playground: jco transpile failed (${transpile.error ?? `exit ${transpile.status}`})`);
  writeNotice('@bytecodealliance/jco transpile failed');
  process.exit(0);
}

cpSync(join(shimDist, 'browser'), join(compilerDir, 'shims/browser'), { recursive: true });
cpSync(join(shimDist, 'common'), join(compilerDir, 'shims/common'), { recursive: true });

const stats = walk(outDir);
const wasmPath = join(compilerDir, 'mitosis_rs_component.core.wasm');
const jsPath = join(compilerDir, 'mitosis_rs_component.js');
const wasmSize = sizeOf(wasmPath) || sizeOf(componentPath);
const jsSize = sizeOf(jsPath);
const shimsSize = walk(join(compilerDir, 'shims')).sum;

console.log(
  `sync-playground: generated ${relative(repoRoot, outDir)} — ${stats.files} files, ${mib(stats.sum)} total`,
);
console.log(
  `sync-playground: sizes: compiler js ${kib(jsSize)}, wasm ${kib(wasmSize)}, shims ${kib(shimsSize)}`,
);
