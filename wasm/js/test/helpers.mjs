// Shared helpers of the tests. The tests read the repository in place and never write to it.
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');

/** The files `*.feature` of a family folder of spec/features/, read in place. */
export function featureFiles(family) {
  const dir = join(ROOT, 'spec', 'features', family);
  return readdirSync(dir).filter((f) => f.endsWith('.feature')).sort().map((f) => join(dir, f));
}

/** Sends requests to the Rust adapter (a different process for the whole batch). */
export function rustAdapter(family, requests) {
  const adapter = process.env.BDD_ADAPTER ?? join(ROOT, 'target', 'debug', 'datelogic-adapter');
  const run = spawnSync(adapter, [], {
    input: JSON.stringify({ family, requests }), encoding: 'utf8', maxBuffer: 1 << 26,
    env: { PATH: process.env.PATH, TZ: 'Etc/UTC', LANG: 'C.UTF-8', LC_ALL: 'C.UTF-8' },
  });
  if (run.status !== 0) throw new Error(`adapter failed: ${run.stderr}`);
  return JSON.parse(run.stdout).results;
}

export { readFileSync };
