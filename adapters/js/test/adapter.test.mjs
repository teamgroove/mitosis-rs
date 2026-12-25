// Nine-case adapter test matrix from docs/ADAPTER-TESTS.md (t1..t9).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
import { compile as compiler } from '../out/mitosis_rs_component.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../..');
const source = readFileSync(
  resolve(root, 'testdata/components/counter.lite.tsx'),
  'utf8',
);

// jco throws the result's error variant; if a binding returns it instead,
// surface the message either way without inventing a wrapper API.
function runOrThrow(fn) {
  try {
    const value = fn();
    if (value && typeof value === 'object' && 'err' in value) {
      return { value: undefined, message: String(value.err) };
    }
    return { value, message: undefined };
  } catch (error) {
    const message =
      error && typeof error === 'object' && 'payload' in error && typeof error.payload === 'string'
        ? error.payload
        : String(error?.message ?? error);
    return { value: undefined, message };
  }
}

test('t1 targets', () => {
  const targets = compiler.targets();
  assert.equal(targets.length, 21);
  assert.ok(targets.includes('react'));
  assert.ok(targets.includes('svelte'));
  assert.ok(targets.includes('webcomponent'));
});

test('t2 compile react', () => {
  const code = compiler.compile(source, 'counter.lite.tsx', 'react');
  assert.equal(typeof code, 'string');
  assert.ok(code.includes('function Counter'));
  assert.ok(code.includes('useState'));
});

test('t3 compile svelte', () => {
  const code = compiler.compile(source, 'counter.lite.tsx', 'svelte');
  assert.equal(typeof code, 'string');
  assert.ok(code.includes('<script>'));
  assert.ok(code.includes('{#if count > 0}'));
});

test('t4 compile unknown target', () => {
  const { value, message } = runOrThrow(() =>
    compiler.compile(source, 'counter.lite.tsx', 'gibtsnicht'),
  );
  assert.equal(value, undefined, 'expected an error, got a result');
  assert.match(message, /gibtsnicht/);
});

test('t5 compile invalid source', () => {
  const { value, message } = runOrThrow(() =>
    compiler.compile('export default function (', 'counter.lite.tsx', 'react'),
  );
  assert.equal(value, undefined, 'expected an error, got a result');
  assert.ok(typeof message === 'string' && message.length > 0, 'expected a non-empty error message');
});

test('t6 emit ir', () => {
  const ir = compiler.emitIr(source);
  const data = JSON.parse(ir);
  assert.equal(data['@type'], '@builder.io/mitosis/component');
  assert.equal(data.name, 'Counter');
});

test('t7 compile project', () => {
  const files = [
    ['App.lite.tsx', source],
    ['Header.lite.tsx', source.replaceAll('Counter', 'Header')],
  ];
  const result = Object.fromEntries(compiler.compileProject(files, 'App.lite.tsx', 'react'));
  assert.deepEqual(Object.keys(result).sort(), ['App.jsx', 'Header.jsx']);
  assert.ok(result['App.jsx'].includes('function Counter'));
  assert.ok(result['Header.jsx'].includes('function Header'));
});

test('t8 compile project unknown target', () => {
  const { value, message } = runOrThrow(() =>
    compiler.compileProject([['App.lite.tsx', source]], 'App.lite.tsx', 'gibtsnicht'),
  );
  assert.equal(value, undefined, 'expected an error, got a result');
  assert.match(message, /gibtsnicht/);
});

function firstDiffHint(expected, actual) {
  const expLines = expected.split('\n');
  const actLines = actual.split('\n');
  const count = Math.max(expLines.length, actLines.length);
  for (let i = 0; i < count; i++) {
    const e = i < expLines.length ? expLines[i] : '<missing>';
    const a = i < actLines.length ? actLines[i] : '<missing>';
    if (e !== a) {
      return `first differing line ${i + 1}: expected ${JSON.stringify(e.slice(0, 120))}, got ${JSON.stringify(a.slice(0, 120))}`;
    }
  }
  return `bytes differ (expected ${Buffer.byteLength(expected)}, got ${Buffer.byteLength(actual)})`;
}

test('t9 all-targets parity', () => {
  const targetList = compiler.targets();
  assert.equal(targetList.length, 21);
  const goldenDir = resolve(root, 'testdata/golden/targets/counter');
  for (const target of targetList) {
    const goldenPath = resolve(goldenDir, `${target}.txt`);
    const expected = readFileSync(goldenPath);
    const actual = compiler.compile(source, 'counter.lite.tsx', target);
    const actualBytes = Buffer.from(actual, 'utf8');
    if (!actualBytes.equals(expected)) {
      const hint = firstDiffHint(expected.toString('utf8'), actual);
      assert.fail(`target ${target}: ${hint}`);
    }
  }
});
