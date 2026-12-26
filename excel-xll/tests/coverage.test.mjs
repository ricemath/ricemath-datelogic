// Coverage test: each function of docs/language-surface.md is in the add-in, or its page names it
// with a reason ("not written yet" is no reason).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { join } from 'node:path';
import { ROOT, hostLines, readFileSync } from './helpers.mjs';
import { udfs } from './errors.test.mjs';

const page = readFileSync(join(ROOT, 'docs', 'language-surface.md'), 'utf8');
const readme = readFileSync(join(ROOT, 'excel-xll', 'README.md'), 'utf8');
const rows = page.split('\n').filter((l) => l.startsWith('| `'))
  .map((l) => l.slice(1, -1).split('|').map((c) => c.trim()));
const ids = new Set(udfs.map((u) => `rm_datelogic_${u.id}`));

test('the page has rows and the add-in table is the list', () => {
  assert.ok(rows.length >= 299);
  const listed = hostLines([]).length; // the host starts
  assert.equal(listed, 0);
});

test('each row has a function in the add-in or a reason on the user page', () => {
  let inAddIn = 0;
  let withReason = 0;
  for (const cells of rows) {
    const c = /^`(rm_datelogic_\w+)`$/.exec(cells[1] ?? '');
    if (c && ids.has(c[1])) {
      assert.ok(readme.includes(`DATELOGIC.${c[1].slice(13).toUpperCase()}`), `${c[1]} is not on the user page`);
      inAddIn += 1;
    } else if (c) {
      assert.ok(readme.includes(`\`${c[1]}\``), `${c[1]}: no reason on the user page`);
      withReason += 1;
    } else {
      assert.ok(readme.includes(`\`${cells[0]}\``), `${cells[0]}: no reason on the user page`);
      assert.ok((cells[1] ?? '').length >= 20, `${cells[0]}: the page has no reason`);
      withReason += 1;
    }
  }
  assert.equal(inAddIn + withReason, rows.length);
  assert.ok(inAddIn >= 40, `only ${inAddIn} functions`);
});

test('no reason on the user page is "not written yet"', () => {
  const reasons = readme.split('### Functions that the add-in does not have')[1] ?? '';
  assert.ok(reasons.length > 500);
  assert.doesNotMatch(reasons.replace(/`[^`]*`/g, ""), /not written yet|todo|later/i);
});

test('each function of the list is in the host table', () => {
  const out = hostLines(udfs.map((u) => `${u.id}|`));
  out.forEach((line, i) => assert.notEqual(line, 'e:#NAME?', `${udfs[i].id} is not in the table`));
});
