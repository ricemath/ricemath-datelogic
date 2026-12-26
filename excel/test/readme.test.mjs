// The example of the user page runs, and its output is the output on the page.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';
import { join } from 'node:path';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';
import { ROOT, readFileSync } from '../../wasm/js/test/helpers.mjs';

test('the example of README.md prints the output of README.md', () => {
  const page = readFileSync(join(ROOT, 'excel', 'README.md'), 'utf8');
  const code = /```js\n([\s\S]*?)```/.exec(page)?.[1];
  const output = /Output:\n\n```text\n([\s\S]*?)```/.exec(page)?.[1];
  assert.ok(code && output, 'the page has an example and its output');
  const index = pathToFileURL(join(ROOT, 'excel', 'dist', 'functions.js')).href;
  const file = join(mkdtempSync(join(tmpdir(), 'dl-excel-example-')), 'example.mjs');
  writeFileSync(file, code.replace("'@ricemath/datelogic-excel'", `'${index}'`));
  const run = spawnSync(process.execPath, [file], { encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  assert.equal(run.stdout, output);
});

test('the page says what Excel cannot do with dates', () => {
  const page = readFileSync(join(ROOT, 'excel', 'README.md'), 'utf8');
  assert.match(page, /no date before 1900/);
  assert.match(page, /no time zone/);
  assert.match(page, /clock of\s+the system/);
  assert.ok(!/registry|npm install/i.test(page), 'the page does not say that a package is in a registry');
});
