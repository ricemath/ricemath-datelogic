// One invalid input for each function: the caller gets a DatelogicError with a kind and the name of
// the argument, and the process does not stop.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import * as dl from '../index.js';
import { signatures } from '../signatures.js';

test('every function rejects an invalid first argument with kind and argument name', () => {
  assert.equal(signatures.length, dl.functionNames.length);
  for (const sig of signatures) {
    const first = sig.params.find((p) => !p.kind.startsWith('o:'));
    if (first === undefined) continue; // takes no input: nothing can be invalid
    assert.throws(() => dl[sig.name](null), (error) => {
      assert.ok(error instanceof dl.DatelogicError, sig.name);
      assert.equal(error.kind, 'invalid-type', sig.name);
      assert.equal(error.argument, first.name, sig.name);
      assert.equal(error.reason, 0);
      return true;
    }, sig.name);
  }
  assert.equal(dl.calendarDaysInMonth(2040, 2), 29, 'the module still works');
});

test('a call without arguments names the missing argument', () => {
  assert.throws(() => dl.calendarWeekday(2040, 1), (e) => e.kind === 'invalid-type' && e.argument === 'day');
  assert.throws(() => dl.calendarWeekday(1, 2, 3, 4), (e) => e.kind === 'invalid-arguments');
});

test('the library rejects a date that does not exist', () => {
  for (const call of [() => dl.calendarDaysInMonth(2040, 13), () => dl.calendarDayNumber(2040, 2, 30), () => dl.calendarWeekday(2040, 0, 1)]) {
    assert.throws(call, (e) => e instanceof dl.DatelogicError && e.kind === 'error' && e.reason > 0);
  }
  assert.throws(() => dl.calendarDayOfYear(2040, 2, 30), (e) => e.kind === 'error');
  assert.throws(() => dl.calendarIsLeapYear(2.5), (e) => e.kind === 'invalid-type' && e.argument === 'year');
  assert.throws(() => dl.calendarDateOfDayNumber(1e300), (e) => e.argument === 'number');
});

test('a freed handle and a handle of the wrong type are rejected', () => {
  const settings = dl.createSettings();
  assert.throws(() => dl.recurrenceRecurrenceFrequencyText(settings), (e) => e.kind === 'invalid-type' && e.argument === 'handle');
  settings.free();
  assert.throws(() => dl.settingsContextGet(settings, 'language'), (e) => e.kind === 'freed-handle' && e.argument === 'handle');
  assert.throws(() => dl.createSettings({ dateOrder: 'sideways' }), (e) => e.argument === 'dateOrder');
});

test('dates: plain objects, ISO text and Date', () => {
  const d = dl.fromIso('2040-02-29T16:05:09+01:00');
  assert.equal(d.offsetSeconds, 3600);
  assert.equal(dl.toIso(d), '2040-02-29T16:05:09+01:00');
  assert.equal(dl.toDate(d).toISOString(), '2040-02-29T15:05:09.000Z');
  assert.deepEqual(dl.fromDate(new Date('2040-02-29T15:05:09Z')), { year: 2040, month: 2, day: 29, hour: 15, minute: 5, second: 9, offsetSeconds: 0, zoneIndex: 0 });
  assert.equal(dl.calendarEpochSeconds(new Date(Date.UTC(2040, 1, 29, 15, 5, 9))), 2224000000 + 0 * 1 + (Date.UTC(2040, 1, 29, 15, 5, 9) / 1000 - 2224000000));
  assert.throws(() => dl.fromIso('yesterday'), (e) => e.kind === 'invalid-date-text');
  assert.throws(() => dl.fromDate(new Date(NaN)), (e) => e.argument === 'date');
});

test('a present time that is left out is the clock of the system', () => {
  const settings = dl.createSettings();
  const r = dl.recurrenceRecurrenceNew();
  dl.recurrenceRecurrenceSetFrequency(r, settings, undefined, 'every day');
  dl.recurrenceSetAnchor(r, '2040-01-01');
  const left = dl.recurrenceRecurrenceDates(r, settings, undefined, '2040-01-01', '2040-01-05');
  const given = dl.recurrenceRecurrenceDates(r, settings, new Date(), '2040-01-01', '2040-01-05');
  assert.deepEqual(left, given);
  assert.equal(left.length, 5);
  r.free();
  settings.free();
});
