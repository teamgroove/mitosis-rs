import { execFileSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export type Component = 'button' | 'counter' | 'form' | 'list' | 'slots';
export type Target = 'react' | 'svelte' | 'vue' | 'html' | 'solid';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const origWrapper = path.join(repoRoot, 'scripts', 'orig.sh');

/**
 * Calls scripts/orig.sh <component> <target> and returns its stdout.
 * A non-zero exit code is thrown as an error.
 */
export function compile(component: Component, target: Target): string {
  try {
    return execFileSync(origWrapper, [component, target], {
      cwd: repoRoot,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
      maxBuffer: 64 * 1024 * 1024,
    });
  } catch (error) {
    const failure = error as { status?: number | null; stderr?: string | Buffer };
    const stderr = failure.stderr ? failure.stderr.toString().trim() : '';
    throw new Error(stderr || `scripts/orig.sh exits with ${failure.status ?? 'signal'}`);
  }
}
