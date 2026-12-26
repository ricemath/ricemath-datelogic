// The example of the user page: the gate runs it, and its output is the output on the page.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { join } from 'node:path';
import { ROOT, hostLines, readFileSync } from './helpers.mjs';

const page = readFileSync(join(ROOT, 'excel-xll', 'README.md'), 'utf8');
const block = (heading) => {
  const part = page.split(`\n## ${heading}\n`)[1];
  return part.split('```')[1].replace(/^\n/, '').trimEnd().split('\n');
};

test('the output of the example is the output on the page', () => {
  const input = block('Example');
  assert.deepEqual(hostLines(input), block('Output'));
});

test('the page has no text about the registry or the work on the repository', () => {
  assert.doesNotMatch(page, /crates\.io|PyPI|npm install|published/i);
});
