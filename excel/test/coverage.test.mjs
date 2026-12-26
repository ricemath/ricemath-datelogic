// Coverage test: each function of docs/language-surface.md is in excel/, or its page names it with a
// reason ("not written yet" is no reason). The generated files agree with the functions.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { join } from 'node:path';
import { functionIds } from '../dist/functions.js';
import { ROOT, readFileSync } from '../../wasm/js/test/helpers.mjs';

const rows = readFileSync(join(ROOT, 'docs', 'language-surface.md'), 'utf8')
  .split('\n')
  .filter((l) => l.startsWith('| `'))
  .map((l) => l.slice(1, -1).split('|').map((c) => c.trim()));

test('the page has rows and the package has functions', () => {
  assert.ok(rows.length >= 299);
  assert.ok(functionIds.length >= 60, `${functionIds.length} functions`);
});

test('each row has an Excel function, or a reason on the page', () => {
  const carried = new Set();
  for (const cells of rows) {
    const c = /^`rm_datelogic_(\w+)`$/.exec(cells[1] ?? '');
    if (c === null) continue; // a Rust-only row: its reason is in the second column and the section Rust only
    const id = c[1].toUpperCase();
    const excel = cells[4] ?? '';
    if (functionIds.includes(id)) {
      assert.equal(excel, 'yes', `${cells[0]}: the package has ${id}, the page says "${excel}"`);
      carried.add(id);
    } else {
      assert.ok(excel.startsWith('no: '), `${cells[0]}: no Excel function and no reason ("${excel}")`);
      const reason = excel.slice(4);
      assert.ok(reason.length >= 20, `${cells[0]}: the reason is too short`);
      assert.ok(!/not written yet|todo|later/i.test(reason), `${cells[0]}: "${reason}" is not a reason`);
    }
  }
  const page = readFileSync(join(ROOT, 'docs', 'language-surface.md'), 'utf8');
  for (const id of functionIds) assert.ok(page.includes(`rm_datelogic_${id.toLowerCase()}`), `${id} is not on the page`);
  assert.ok(carried.size >= functionIds.length - 3);
});

test('functions.json and the manifest name the same functions', () => {
  const json = JSON.parse(readFileSync(join(ROOT, 'excel', 'functions.json'), 'utf8'));
  assert.deepEqual(
    json.functions.map((f) => f.id),
    [...functionIds],
  );
  for (const f of json.functions) {
    assert.ok(f.result.dimensionality === 'scalar' || f.result.dimensionality === 'matrix');
    for (const p of f.parameters) assert.ok(['number', 'string'].includes(p.type), `${f.id}.${p.name}`);
  }
  const manifest = readFileSync(join(ROOT, 'excel', 'manifest.xml'), 'utf8');
  assert.ok(manifest.includes('DefaultValue="RICEMATH.DATELOGIC"'));
});

test('the user page names each function', () => {
  const readme = readFileSync(join(ROOT, 'excel', 'README.md'), 'utf8');
  for (const id of functionIds) assert.ok(readme.includes(`RICEMATH.DATELOGIC.${id}`), `${id} is not in README.md`);
});
