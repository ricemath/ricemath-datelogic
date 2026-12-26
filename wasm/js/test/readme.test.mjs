// The example of the user page runs, and its output is the output on the page.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { join } from 'node:path';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';
import { ROOT, readFileSync } from './helpers.mjs';

test('the example of README.md prints the output of README.md', () => {
  const page = readFileSync(join(ROOT, 'wasm', 'js', 'README.md'), 'utf8');
  const code = /```js\n([\s\S]*?)```/.exec(page)?.[1];
  const output = /Output:\n\n```text\n([\s\S]*?)```/.exec(page)?.[1];
  assert.ok(code && output, 'the page has an example and its output');
  const index = pathToFileURL(join(ROOT, 'wasm', 'js', 'index.js')).href;
  const file = join(mkdtempSync(join(tmpdir(), 'dl-example-')), 'example.mjs');
  writeFileSync(file, code.replace("'@ricemath/datelogic'", `'${index}'`));
  const run = spawnSync(process.execPath, [file], { encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.stdout, output);
});
