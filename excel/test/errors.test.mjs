// One invalid input for each function: the caller gets the error kind and the argument name, and the
// process does not stop. Also the date numbers of Excel.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ExcelError, functionSpecs, invoke } from '../dist/functions.js';

const BAD = { number: 'abc', text: 12345, datetime: 'abc', numbers: [['abc']], settings: 5 };

test('every function rejects an invalid input with #VALUE! and the argument name', () => {
  for (const spec of functionSpecs) {
    const index = Math.max(0, spec.params.findIndex((p) => !p.optional));
    const target = spec.params[index];
    const args = spec.params.map((p) => (p === target ? BAD[p.kind] : p.kind === 'text' ? 'x' : p.kind === 'settings' ? '' : p.kind === 'numbers' ? [[1]] : 1));
    const result = invoke(spec.id, args);
    assert.ok(result instanceof ExcelError, `${spec.id} did not give an error`);
    assert.equal(result.code, '#VALUE!', spec.id);
    assert.ok(result.message.includes(target.name), `${spec.id}: "${result.message}" lacks ${target.name}`);
  }
  assert.equal(invoke('CALENDAR_DAYS_IN_MONTH', [2040, 2]), 29, 'the process still works');
});

test('the library rejects a date that does not exist with #NUM!', () => {
  for (const [id, args] of [
    ['CALENDAR_DAYS_IN_MONTH', [2040, 13]],
    ['CALENDAR_DAY_NUMBER', [2040, 2, 30]],
    ['CALENDAR_WEEKDAY', [2040, 0, 1]],
    ['CALENDAR_DAY_OF_YEAR', [2040, 2, 30]],
  ]) {
    const result = invoke(id, args);
    assert.ok(result instanceof ExcelError, id);
    assert.equal(result.code, '#NUM!', id);
    assert.ok(result.message.startsWith(id), result.message);
  }
});

test('a missing input and an unknown function are errors, not exceptions', () => {
  const missing = invoke('CALENDAR_WEEKDAY', [2040, 1]);
  assert.ok(missing instanceof ExcelError && missing.message.includes('day'));
  assert.ok(invoke('NO_SUCH_FUNCTION', []) instanceof ExcelError);
});

test('Excel date numbers: 1900 has a day that did not exist, and no date is before 1900', () => {
  const cases = [
    [1, 0, 1], // 1900-01-01 has the number 1
    [59, 0, 59],
    [61, 0, 61],
  ];
  for (const [serial] of cases) {
    const seconds = invoke('CALENDAR_EPOCH_SECONDS', [serial]);
    assert.equal(typeof seconds, 'number');
    assert.equal(invoke('CALENDAR_CIVIL_FROM_EPOCH', [seconds]), serial, `round trip of ${serial}`);
  }
  assert.equal(invoke('CALENDAR_CIVIL_FROM_EPOCH', [0]), 25569, '1970-01-01');
  assert.equal(invoke('CALENDAR_EPOCH_SECONDS', [45000.5]), 1678838400 + 43200, 'a fraction is the time of day');
  for (const serial of [0, 60, -5, 3000000]) {
    const result = invoke('CALENDAR_EPOCH_SECONDS', [serial]);
    assert.ok(result instanceof ExcelError && result.code === '#NUM!', `serial ${serial}`);
  }
  const before = invoke('CALENDAR_CIVIL_FROM_EPOCH', [-2209075200 - 86400]); // 1899-12-31
  assert.ok(before instanceof ExcelError && before.code === '#NUM!');
});

test('a range gives an array', () => {
  assert.deepEqual(invoke('CALENDAR_DAYS_IN_MONTH', [[[2040], [2041]], 2]), [[29], [28]]);
  assert.deepEqual(invoke('CALENDAR_DAYS_IN_YEAR', [[[2040, 2041]]]), [[366, 365]]);
  assert.deepEqual(invoke('CALENDAR_DAYS_IN_ALL_MONTHS', [2041]), [[31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]]);
  const mixed = invoke('CALENDAR_DAYS_IN_MONTH', [[[2040], [2041]], [[2], [13]]]);
  assert.equal(mixed[0][0], 29);
  assert.ok(mixed[1][0] instanceof ExcelError);
  const shape = invoke('CALENDAR_DAYS_IN_MONTH', [[[2040], [2041]], [[2, 3]]]);
  assert.ok(shape instanceof ExcelError && shape.message.includes('shape'));
});

test('settings are given as text, and the present time can be left out', () => {
  const now = invoke('WORKING_IS_WORKING_TIME', ['2040-02-29T10:00:00', 'workday=09:00-17:00']);
  assert.ok(now !== undefined);
  const bad = invoke('WORKING_IS_WORKING_TIME', ['2040-02-29T10:00:00', 'bogus=1']);
  assert.ok(bad instanceof ExcelError && bad.message.includes('settings'));
});
