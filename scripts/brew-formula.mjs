#!/usr/bin/env node
// Fills the Homebrew formula with the real SHA256 values from a
// SHA256SUMS file of the GitHub release.
//
// Usage:
//   node scripts/brew-formula.mjs <SHA256SUMS> [--version vX.Y.Z] \
//     [--template packaging/homebrew/mitosis-rs.rb] [--out <file|->]
//
// Without --out the formula is updated in place. Before the first release the
// formula intentionally contains placeholders (__SHA256_*__), because the
// hashes are only known after the tag build.

import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';

const TRIPLES = {
  'aarch64-apple-darwin': '__SHA256_AARCH64_APPLE_DARWIN__',
  'x86_64-apple-darwin': '__SHA256_X86_64_APPLE_DARWIN__',
  'aarch64-unknown-linux-gnu': '__SHA256_AARCH64_UNKNOWN_LINUX_GNU__',
  'x86_64-unknown-linux-gnu': '__SHA256_X86_64_UNKNOWN_LINUX_GNU__',
};

function usage(message) {
  if (message) {
    console.error(`Error: ${message}`);
  }
  console.error(
    'Usage: node scripts/brew-formula.mjs <SHA256SUMS> [--version vX.Y.Z] ' +
      '[--template packaging/homebrew/mitosis-rs.rb] [--out <file|->]',
  );
  process.exit(message ? 1 : 0);
}

const args = process.argv.slice(2);
let sumsPath;
let versionArg;
let templatePath = 'packaging/homebrew/mitosis-rs.rb';
let outPath;

for (let i = 0; i < args.length; i += 1) {
  const arg = args[i];
  if (arg === '--help' || arg === '-h') {
    usage();
  } else if (arg === '--version') {
    versionArg = args[++i];
    if (!versionArg) usage('--version requires a value');
  } else if (arg === '--template') {
    templatePath = args[++i];
    if (!templatePath) usage('--template requires a path');
  } else if (arg === '--out') {
    outPath = args[++i];
    if (!outPath) usage('--out requires a path');
  } else if (arg.startsWith('-')) {
    usage(`unknown option: ${arg}`);
  } else if (!sumsPath) {
    sumsPath = arg;
  } else {
    usage(`unexpected argument: ${arg}`);
  }
}

if (!sumsPath) usage('SHA256SUMS path missing');

const sums = new Map();
const inferredVersions = new Set();

for (const rawLine of fs.readFileSync(sumsPath, 'utf8').split(/\r?\n/)) {
  const line = rawLine.trim();
  if (!line || line.startsWith('#')) continue;

  const match = /^([0-9a-fA-F]{64})\s+\*?(.+)$/.exec(line);
  if (!match) {
    usage(`invalid line in ${sumsPath}: ${rawLine}`);
  }
  const [, hash, fileName] = match;
  sums.set(fileName, hash.toLowerCase());

  for (const triple of Object.keys(TRIPLES)) {
    const suffix = `-${triple}.tar.gz`;
    if (fileName.startsWith('mitosis-rs-v') && fileName.endsWith(suffix)) {
      inferredVersions.add(
        fileName.slice('mitosis-rs-v'.length, fileName.length - suffix.length),
      );
    }
  }
}

const hashes = {};
const missing = [];
for (const [triple, placeholder] of Object.entries(TRIPLES)) {
  let found;
  if (versionArg) {
    const version = versionArg.replace(/^v/, '');
    const candidate = `mitosis-rs-v${version}-${triple}.tar.gz`;
    found = sums.get(candidate);
  } else {
    for (const [fileName, hash] of sums) {
      if (fileName.startsWith('mitosis-rs-v') && fileName.endsWith(`-${triple}.tar.gz`)) {
        found = hash;
        break;
      }
    }
  }
  if (!found) {
    missing.push(triple);
  } else {
    hashes[placeholder] = found;
  }
}

if (missing.length > 0) {
  usage(`no SHA256 line for: ${missing.join(', ')}`);
}

let version;
if (versionArg) {
  version = versionArg.replace(/^v/, '');
} else if (inferredVersions.size === 1) {
  const [only] = inferredVersions;
  version = only.replace(/^v/, '');
} else if (inferredVersions.size > 1) {
  usage(`multiple versions in ${sumsPath}: ${[...inferredVersions].join(', ')}`);
} else {
  const formula = fs.readFileSync(templatePath, 'utf8');
  const current = /^\s*version "([^"]+)"/m.exec(formula);
  if (!current) usage('version not found; specify --version');
  version = current[1];
}

if (!/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(version)) {
  usage(`unexpected version: ${version}`);
}

let formula = fs.readFileSync(templatePath, 'utf8');
formula = formula.replace(/^(\s*version )"[^"]+"/m, `$1"${version}"`);

for (const [placeholder, hash] of Object.entries(hashes)) {
  const token = new RegExp(placeholder, 'g');
  const count = (formula.match(token) || []).length;
  if (count !== 1) {
    usage(`placeholder ${placeholder} occurs ${count} times in ${templatePath}`);
  }
  formula = formula.replace(token, hash);
}

if (/__SHA256_[A-Z0-9_]+__/.test(formula)) {
  usage('formula still contains placeholders');
}

if (outPath === '-') {
  process.stdout.write(formula);
} else {
  const destination = outPath || templatePath;
  fs.writeFileSync(destination, formula);
  console.error(`Formula written: ${destination} (version ${version})`);
}
