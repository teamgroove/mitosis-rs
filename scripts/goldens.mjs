#!/usr/bin/env node
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const componentsDir = path.join(repoRoot, 'testdata', 'components');
const goldenDir = path.join(repoRoot, 'testdata', 'golden');

const mitosisRoot = '/home/agents/workspace/projects/mitosis-wasm';
const mitosisBin = path.join(mitosisRoot, 'node_modules', '.bin', 'mitosis');

const require = createRequire(path.join(mitosisRoot, 'package.json'));
const { parseJsx } = require('@builder.io/mitosis');

const targets = ['react', 'svelte', 'vue', 'html', 'solid'];

function sortKeys(value) {
  if (Array.isArray(value)) {
    return value.map(sortKeys);
  }
  if (value !== null && typeof value === 'object') {
    const sorted = {};
    for (const key of Object.keys(value).sort()) {
      sorted[key] = sortKeys(value[key]);
    }
    return sorted;
  }
  return value;
}

function writeGolden(fileName, contents) {
  if (!contents) {
    throw new Error(`Empty golden output for ${fileName}`);
  }
  fs.writeFileSync(path.join(goldenDir, fileName), contents, 'utf8');
}

const components = fs
  .readdirSync(componentsDir)
  .filter((name) => name.endsWith('.lite.tsx'))
  .sort();

if (components.length === 0) {
  throw new Error(`No components found in ${componentsDir}`);
}

fs.rmSync(goldenDir, { recursive: true, force: true });
fs.mkdirSync(goldenDir, { recursive: true });

for (const componentFile of components) {
  const name = componentFile.replace(/\.lite\.tsx$/, '');
  const componentPath = path.join(componentsDir, componentFile);
  const source = fs.readFileSync(componentPath, 'utf8');

  const component = parseJsx(source, { typescript: false });
  const irJson = `${JSON.stringify(sortKeys(component), null, 2)}\n`;
  writeGolden(`${name}.ir.json`, irJson);

  for (const target of targets) {
    const output = execFileSync(mitosisBin, ['compile', '-t', target, componentPath], {
      cwd: repoRoot,
      encoding: 'utf8',
      env: { ...process.env, NO_COLOR: '1', FORCE_COLOR: '0' },
      maxBuffer: 64 * 1024 * 1024,
    });
    writeGolden(`${name}.${target}.txt`, output);
  }
}

console.log(`Generated goldens for ${components.length} components (${components.length * (1 + targets.length)} files).`);
