#!/usr/bin/env node
// Erzeugt aus den Release-Archiven das npm-Paket `mitosis-rs` plus die
// Plattform-Pakete `@teamgroove/mitosis-rs-<plattform>` (Muster wie esbuild:
// schmales Hauptpaket + optionale Plattform-Dependencies).
//
// Aufruf:
//   node scripts/npm-packages.mjs --version v0.0.1 --releases <verzeichnis> \
//     [--out dist/npm] [--pack]
//
// <verzeichnis> enthält die mitgeladenen Release-Assets
// `mitosis-rs-v<version>-<triple>.tar.gz` bzw. `.zip`.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const templateDir = path.join(root, 'packaging', 'npm', 'mitosis-rs');

const PLATFORMS = [
  { key: 'linux-x64-gnu', triple: 'x86_64-unknown-linux-gnu', ext: 'tar.gz', os: 'linux', cpu: 'x64', libc: 'glibc' },
  { key: 'linux-x64-musl', triple: 'x86_64-unknown-linux-musl', ext: 'tar.gz', os: 'linux', cpu: 'x64', libc: 'musl' },
  { key: 'linux-arm64-gnu', triple: 'aarch64-unknown-linux-gnu', ext: 'tar.gz', os: 'linux', cpu: 'arm64', libc: 'glibc' },
  { key: 'darwin-arm64', triple: 'aarch64-apple-darwin', ext: 'tar.gz', os: 'darwin', cpu: 'arm64' },
  { key: 'darwin-x64', triple: 'x86_64-apple-darwin', ext: 'tar.gz', os: 'darwin', cpu: 'x64' },
  { key: 'win32-x64', triple: 'x86_64-pc-windows-msvc', ext: 'zip', os: 'win32', cpu: 'x64' },
];

function fail(message) {
  console.error(`Fehler: ${message}`);
  process.exit(1);
}

function usage() {
  console.error(
    'Aufruf: node scripts/npm-packages.mjs --version vX.Y.Z --releases <dir> ' +
      '[--out dist/npm] [--pack]',
  );
  process.exit(1);
}

const args = process.argv.slice(2);
let versionArg;
let releasesDir;
let outDir = path.join(root, 'dist', 'npm');
let doPack = false;

for (let i = 0; i < args.length; i += 1) {
  const arg = args[i];
  if (arg === '--version') {
    versionArg = args[++i];
    if (!versionArg) usage();
  } else if (arg === '--releases') {
    releasesDir = args[++i];
    if (!releasesDir) usage();
  } else if (arg === '--out') {
    outDir = args[++i];
    if (!outDir) usage();
  } else if (arg === '--pack') {
    doPack = true;
  } else if (arg === '--help' || arg === '-h') {
    usage();
  } else {
    fail(`unbekannte Option: ${arg}`);
  }
}

if (!versionArg || !releasesDir) usage();
const version = versionArg.replace(/^v/, '');
if (!/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(version)) {
  fail(`unerwartete Version: ${versionArg}`);
}
releasesDir = path.resolve(releasesDir);
if (!fs.existsSync(releasesDir) || !fs.statSync(releasesDir).isDirectory()) {
  fail(`Release-Verzeichnis fehlt: ${releasesDir}`);
}

const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'mitosis-rs-npm-'));
process.on('exit', () => fs.rmSync(scratch, { recursive: true, force: true }));

fs.rmSync(outDir, { recursive: true, force: true });
fs.mkdirSync(path.join(outDir, 'platforms'), { recursive: true });
fs.mkdirSync(path.join(outDir, 'packages'), { recursive: true });

const license = path.join(root, 'LICENSE');

for (const platform of PLATFORMS) {
  const archiveName = `mitosis-rs-v${version}-${platform.triple}.${platform.ext}`;
  const archivePath = path.join(releasesDir, archiveName);
  if (!fs.existsSync(archivePath)) {
    fail(`Release-Archiv fehlt: ${archivePath}`);
  }

  const extractDir = path.join(scratch, platform.key);
  fs.mkdirSync(extractDir, { recursive: true });

  if (platform.ext === 'tar.gz') {
    execFileSync('tar', ['-xzf', archivePath, '-C', extractDir]);
  } else {
    try {
      execFileSync('unzip', ['-q', archivePath, '-d', extractDir]);
    } catch {
      execFileSync('python3', ['-m', 'zipfile', '-e', archivePath, extractDir]);
    }
  }

  const exe = platform.os === 'win32' ? '.exe' : '';
  for (const tool of ['mitosis-rs', 'mitosis-rs-build']) {
    const source = path.join(extractDir, `${tool}${exe}`);
    if (!fs.existsSync(source)) {
      fail(`${tool}${exe} fehlt in ${archiveName}`);
    }
  }

  const packageName = `@teamgroove/mitosis-rs-${platform.key}`;
  const packageDir = path.join(outDir, 'platforms', platform.key);
  fs.mkdirSync(path.join(packageDir, 'bin'), { recursive: true });

  for (const tool of ['mitosis-rs', 'mitosis-rs-build']) {
    const destination = path.join(packageDir, 'bin', `${tool}${exe}`);
    fs.copyFileSync(path.join(extractDir, `${tool}${exe}`), destination);
    if (platform.os !== 'win32') fs.chmodSync(destination, 0o755);
  }
  fs.copyFileSync(license, path.join(packageDir, 'LICENSE'));

  const platformPackage = {
    name: packageName,
    version,
    description: `Native ${platform.key} binaries for mitosis-rs`,
    license: 'MIT',
    repository: {
      type: 'git',
      url: 'https://github.com/teamgroove/mitosis-rs.git',
    },
    homepage: 'https://github.com/teamgroove/mitosis-rs',
    os: [platform.os],
    cpu: [platform.cpu],
    ...(platform.libc ? { libc: [platform.libc] } : {}),
    files: ['bin', 'LICENSE'],
  };
  fs.writeFileSync(
    path.join(packageDir, 'package.json'),
    `${JSON.stringify(platformPackage, null, 2)}\n`,
  );

  console.log(`Plattform-Paket vorbereitet: ${packageName} (${platform.triple})`);
}

const mainDir = path.join(outDir, 'packages', 'mitosis-rs');
fs.cpSync(templateDir, mainDir, { recursive: true });
fs.copyFileSync(license, path.join(mainDir, 'LICENSE'));
const mainPackagePath = path.join(mainDir, 'package.json');
const mainPackage = JSON.parse(fs.readFileSync(mainPackagePath, 'utf8'));
mainPackage.version = version;
for (const name of Object.keys(mainPackage.optionalDependencies || {})) {
  mainPackage.optionalDependencies[name] = version;
}
fs.writeFileSync(mainPackagePath, `${JSON.stringify(mainPackage, null, 2)}\n`);
for (const bin of ['bin/mitosis-rs.js', 'bin/mitosis-rs-build.js']) {
  fs.chmodSync(path.join(mainDir, bin), 0o755);
}
console.log(`Hauptpaket vorbereitet: ${mainPackage.name}@${version}`);

if (doPack) {
  const tarballsDir = path.join(outDir, 'tarballs');
  fs.mkdirSync(tarballsDir, { recursive: true });
  const dirs = [
    ...PLATFORMS.map((platform) => path.join(outDir, 'platforms', platform.key)),
    mainDir,
  ];
  for (const dir of dirs) {
    execFileSync('npm', ['pack', '--pack-destination', tarballsDir], {
      cwd: dir,
      stdio: 'inherit',
    });
  }
  console.log(`Tarballs erzeugt in ${tarballsDir}`);
}
