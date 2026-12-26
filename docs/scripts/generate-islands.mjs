#!/usr/bin/env node
// Generates the four hydrated island implementations from one copied Mitosis source:
//   docs/src/islands/counter.lite.tsx
//     -> docs/src/generated/react/Counter.jsx
//     -> docs/src/generated/svelte/Counter.svelte
//     -> docs/src/generated/vue/Counter.vue
//     -> docs/src/generated/solid/Counter.jsx
//
// Builds the Rust CLI first (cargo build -q -p mitosis-rs-cli) and invokes
// target/debug/mitosis-rs -t <target> <file> for every framework. If cargo or the
// compiler fails, this script exits non-zero and names the exact command that failed:
// the docs build must not silently ship without the islands.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const siteRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repoRoot = resolve(siteRoot, '..');
const source = join(siteRoot, 'src/islands/counter.lite.tsx');
const outRoot = join(siteRoot, 'src/generated');
const cli = join(repoRoot, 'target/debug/mitosis-rs');
const cargoCommand = 'cargo build -q -p mitosis-rs-cli';

const targets = [
  { target: 'react', output: 'react/Counter.jsx' },
  { target: 'svelte', output: 'svelte/Counter.svelte' },
  { target: 'vue', output: 'vue/Counter.vue' },
  { target: 'solid', output: 'solid/Counter.jsx' },
];

function fail(message) {
  console.error(`generate-islands: ${message}`);
  process.exit(1);
}

function commandLine(command, args) {
  return [command, ...args].join(' ');
}

if (!existsSync(source)) {
  fail(`source not found: ${relative(repoRoot, source)}`);
}

// Force the documented repo-local target directory so target/debug/mitosis-rs is
// exactly where the spec says it is, even when CARGO_TARGET_DIR is set in the shell.
const env = { ...process.env };
delete env.CARGO_TARGET_DIR;

console.log(`generate-islands: ${cargoCommand} (in ${relative(repoRoot, repoRoot) || '.'})`);
const build = spawnSync('cargo', ['build', '-q', '-p', 'mitosis-rs-cli'], {
  cwd: repoRoot,
  env,
  stdio: 'inherit',
});
if (build.error) {
  fail(`command failed: ${cargoCommand} (${build.error.message})`);
}
if (build.status !== 0) {
  fail(`command failed: ${cargoCommand} (exit ${build.status ?? build.signal})`);
}
if (!existsSync(cli)) {
  fail(`command did not produce ${relative(repoRoot, cli)}: ${cargoCommand}`);
}

rmSync(outRoot, { recursive: true, force: true });
for (const { target, output } of targets) {
  const args = ['-t', target, source];
  const invocation = commandLine(cli, args);
  const result = spawnSync(cli, args, { cwd: repoRoot, encoding: 'utf8' });
  if (result.error) {
    fail(`command failed: ${relative(repoRoot, cli)} -t ${target} ${relative(repoRoot, source)} (${result.error.message})`);
  }
  if (result.status !== 0) {
    if (result.stderr) process.stderr.write(result.stderr);
    fail(`command failed: ${relative(repoRoot, cli)} -t ${target} ${relative(repoRoot, source)} (exit ${result.status ?? result.signal})`);
  }
  const outPath = join(outRoot, output);
  mkdirSync(dirname(outPath), { recursive: true });
  writeFileSync(outPath, result.stdout);
  console.log(
    `generate-islands: ${relative(repoRoot, outPath)} ← ${target} (${Buffer.byteLength(result.stdout)} bytes)`,
  );
}
console.log(
  `generate-islands: generated ${targets.length} islands from ${relative(repoRoot, source)}: ${targets.map((t) => t.target).join(', ')}`,
);
