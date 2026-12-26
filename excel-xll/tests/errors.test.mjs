// An input that the library rejects gives #VALUE! or #NUM!, with the error kind and the argument
// name, and the process does not stop: the next call works.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ROOT, hostLines, readFileSync } from './helpers.mjs';
import { join } from 'node:path';

export const udfs = [...readFileSync(join(ROOT, 'excel-xll', 'src', 'udf_list.h'), 'utf8')
  .matchAll(/^UDF\((\w+), (\d+), (\d+), "([^"]*)"/gm)]
  .map((m) => ({ id: m[1], argc: Number(m[2]), required: Number(m[3]), names: m[4].split(',').filter(Boolean) }));

test('one invalid input for each function gives #VALUE! with the argument name', () => {
  const withArgs = udfs.filter((u) => u.required > 0);
  assert.ok(withArgs.length >= 40);
  // A text where a number or a date is needed, and a number where a text is needed, in the first argument.
  const lines = [];
  for (const u of withArgs) {
    const rest = Array(u.argc - 1).fill('1');
    lines.push([u.id, 's:bad', ...rest].join('|'));
    lines.push([u.id, '1', ...rest].join('|'));
    lines.push('calendar_is_leap_year|2024'); // after each error the process works
  }
  const out = hostLines(lines);
  withArgs.forEach((u, i) => {
    const text = out[3 * i];
    const number = out[3 * i + 1];
    const want = new RegExp(`^e:#VALUE! kind=type argument=${u.names[0]}$`);
    assert.ok(want.test(text) || want.test(number), `${u.id}: ${text} / ${number}`);
    assert.equal(out[3 * i + 2], 'b:1');
  });
});

test('a missing argument and an input that the library rejects', () => {
  const out = hostLines([
    'calendar_days_in_month|2024', 'calendar_days_in_month|2024|13', 'calendar_days_in_month|2024|b:1',
    'calendar_days_in_month|1e300|2', 'calendar_civil_from_epoch|', 'calendar_weekday|2024|2|30',
    'no_such_function|1', 'last_error',
  ]);
  assert.equal(out[0], 'e:#VALUE! kind=missing argument=month');
  assert.match(out[1], /^e:#NUM! kind=error argument=\w+ reason=\d+$/);
  assert.equal(out[2], 'n:31');
  assert.equal(out[3], 'e:#NUM! kind=range argument=year');
  assert.equal(out[4], 'e:#VALUE! kind=missing argument=seconds');
  assert.match(out[5], /^e:#NUM! kind=error /);
  assert.equal(out[6], 'e:#NAME?');
  assert.match(out[7], /^s:kind=error /);
});

test('a date number before 1900-03-01 is #NUM! and a date number gives the date back', () => {
  const out = hostLines(['calendar_is_valid_date_time|60', 'calendar_is_valid_date_time|45000', 'calendar_civil_from_epoch|-3000000000']);
  assert.match(out[0], /^e:#NUM! kind=range argument=value$/);
  assert.equal(out[1], 'b:1');
  assert.match(out[2], /^e:#NUM! kind=range argument=result$/);
});
