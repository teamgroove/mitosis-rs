const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

function isMusl() {
  if (process.platform !== 'linux') return false;
  try {
    const report =
      typeof process.report?.getReport === 'function' ? process.report.getReport() : null;
    if (report?.header) {
      return !report.header.glibcVersionRuntime;
    }
  } catch {
    // Fall through: assume glibc when the runtime report is unavailable.
  }
  return false;
}

function platformKey() {
  const { platform, arch } = process;
  if (platform === 'linux') {
    if (arch === 'x64') return isMusl() ? 'linux-x64-musl' : 'linux-x64-gnu';
    if (arch === 'arm64') return 'linux-arm64-gnu';
  } else if (platform === 'darwin') {
    if (arch === 'arm64') return 'darwin-arm64';
    if (arch === 'x64') return 'darwin-x64';
  } else if (platform === 'win32') {
    if (arch === 'x64') return 'win32-x64';
  }
  return null;
}

module.exports = function run(tool) {
  const key = platformKey();
  if (!key) {
    console.error(
      `mitosis-rs: keine passende Plattform-Binary für ${process.platform}/${process.arch}`,
    );
    process.exit(1);
  }

  const packageName = `@teamgroove/mitosis-rs-${key}`;
  let packageJsonPath;
  try {
    packageJsonPath = require.resolve(`${packageName}/package.json`);
  } catch {
    console.error(
      `mitosis-rs: Optional-Dependency ${packageName} ist nicht installiert. ` +
        'Bitte das npm-Paket ohne --omit=optional installieren.',
    );
    process.exit(1);
  }

  const executable = process.platform === 'win32' ? `${tool}.exe` : tool;
  const binary = path.join(path.dirname(packageJsonPath), 'bin', executable);
  if (!fs.existsSync(binary)) {
    console.error(`mitosis-rs: Binary fehlt: ${binary}`);
    process.exit(1);
  }
  if (process.platform !== 'win32') {
    try {
      fs.chmodSync(binary, 0o755);
    } catch {
      // Ignore read-only installs; the tarball already carries mode 0755.
    }
  }

  const result = spawnSync(binary, process.argv.slice(2), { stdio: 'inherit' });
  if (result.error) {
    console.error(`mitosis-rs: konnte ${binary} nicht starten: ${result.error.message}`);
    process.exit(1);
  }
  if (result.signal) {
    process.kill(process.pid, result.signal);
  }
  process.exit(result.status ?? 1);
};
