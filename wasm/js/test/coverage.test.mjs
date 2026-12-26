// Coverage test: each function of docs/language-surface.md is in the package, or its page names it
// with a reason ("not written yet" is no reason).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { join } from 'node:path';
import * as dl from '../index.js';
import { ROOT, readFileSync } from './helpers.mjs';
import { signatures } from '../signatures.js';

const rows = readFileSync(join(ROOT, 'docs', 'language-surface.md'), 'utf8').split('\n')
  .filter((l) => l.startsWith('| `'))
  .map((l) => l.slice(1, -1).split('|').map((c) => c.trim()));

test('the page has rows', () => assert.ok(rows.length >= 299));

test('each row has a function in the package or a reason on the page', () => {
  const byC = new Map(signatures.map((s) => [s.c, s.name]));
  let inPackage = 0;
  let withReason = 0;
  for (const cells of rows) {
    const rust = cells[0];
    const c = /^`(rm_datelogic_\w+)`$/.exec(cells[1] ?? '');
    if (c) {
      const name = byC.get(c[1]);
      assert.ok(name, `${rust}: ${c[1]} is not in the package`);
      assert.equal(typeof dl[name], 'function', `${rust}: ${name} is not exported`);
      assert.ok(dl.functionNames.includes(name));
      inPackage += 1;
    } else {
      const reason = cells[1] ?? '';
      assert.ok(reason.length >= 20, `${rust}: no reason on the page`);
      assert.ok(!/not written yet|todo|later/i.test(reason), `${rust}: "${reason}" is not a reason`);
      withReason += 1;
    }
  }
  assert.equal(inPackage + withReason, rows.length);
  assert.ok(inPackage >= 130);
});

test('each function of the package is on the page or is a helper that the page names', () => {
  const page = readFileSync(join(ROOT, 'docs', 'language-surface.md'), 'utf8');
  for (const sig of signatures) assert.ok(page.includes(sig.c), `${sig.c} is not on the page`);
});

test('the README names each function of the package', () => {
  const readme = readFileSync(join(ROOT, 'wasm', 'js', 'README.md'), 'utf8');
  for (const sig of signatures) assert.ok(readme.includes(`\`${sig.name}(`), `${sig.name} is not in README.md`);
});
