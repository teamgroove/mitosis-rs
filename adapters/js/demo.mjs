// Lädt die per `jco transpile` erzeugte Component-Bindung und ruft
// `compile(source, path, target)` auf — byte-genau zur CLI-Ausgabe.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, resolve } from 'node:path';
import { compile as compiler } from './out/mitosis_rs_component.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const rel = 'testdata/components/counter.lite.tsx';
const source = readFileSync(resolve(root, rel), 'utf8');

const code = compiler.compile(source, rel, 'react');
// Wie `println!` der CLI: nach dem Generator-Text genau ein Newline.
// Roh ausgeben: die Component liefert den Code so, wie der Generator ihn erzeugt.
// Kein zusätzliches Newline — sonst vergleicht das Demo seine eigene Politur mit.
process.stdout.write(code);
