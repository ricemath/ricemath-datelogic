// Shared helpers of the tests. The tests read the repository in place and never write to it.
import { spawnSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
export { readFileSync };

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

const HOST = process.env.XLL_HOST ?? join(ROOT, 'target', 'xll', 'host');

/** Runs lines `FUNCTION|arg|arg` in the host program; gives one output line for each input line. */
export function hostLines(lines) {
  const run = spawnSync(HOST, [], { input: `${lines.join('\n')}\n`, encoding: 'utf8', maxBuffer: 1 << 26 });
  if (run.status !== 0) throw new Error(`host failed: ${run.stderr}`);
  return run.stdout.split('\n').slice(0, lines.length);
}

const cell = (v) => (typeof v === 'string' ? (/^[sb]:/.test(v) ? v : `s:${v}`) : String(v));

/** One call of a function of the add-in; an argument is a number, a text with the prefix s: or null (missing). */
export function hostCall(id, args) {
  return hostLines([[id, ...args.map((a) => (a === null ? '' : cell(a)))].join('|')])[0];
}

/** Excel date number to [year, month, day, hour, minute, second] (the test side only). */
export function fromSerial(serial) {
  const ms = Math.round((serial - 25569) * 86400000);
  const d = new Date(ms);
  const date = [d.getUTCFullYear(), d.getUTCMonth() + 1, d.getUTCDate()];
  return ms % 86400000 === 0 ? date : [...date, d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds()];
}
