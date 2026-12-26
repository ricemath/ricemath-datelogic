// Scenario replay: scenarios of spec/features/ are read in place, turned into calls of the package,
// and each result is compared with the result that the Rust adapter gives for the same request.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import * as dl from '../index.js';
import { featureFiles, readFileSync, rustAdapter } from './helpers.mjs';

// The functions of protocol section 2.1 that the package carries, with the calendar profile.
const CALENDAR = {
  'leap-year': (y) => dl.calendarIsLeapYear(y),
  'days-in-year': (y) => dl.calendarDaysInYear(y),
  'days-in-month': (y, m) => dl.calendarDaysInMonth(y, m),
  'days-in-all-months': (y) => dl.calendarDaysInAllMonths(y),
  weekday: (y, m, d) => dl.calendarWeekday(y, m, d),
  'day-of-year': (y, m, d) => dl.calendarDayOfYear(y, m, d),
  'day-number': (a, m, d) => {
    if (m === undefined) {
      const v = dl.calendarDateOfDayNumber(a);
      return [v.year, v.month, v.day];
    }
    return dl.calendarDayNumber(a, m, d);
  },
};

/** The rows of the Examples tables of a feature file, each with the When step of its outline. */
function outlines(path) {
  const rows = [];
  let step = null;
  let header = null;
  for (const raw of readFileSync(path, 'utf8').split('\n')) {
    const line = raw.trim();
    if (line.startsWith('Scenario Outline')) { step = null; header = null; }
    if (line.startsWith('When ') && step === null) step = line.slice(5);
    if (line.startsWith('|') && step !== null) {
      const cells = line.slice(1, -1).split('|').map((c) => c.trim());
      if (header === null) header = cells;
      else rows.push({ step, row: Object.fromEntries(header.map((h, i) => [h, cells[i]])) });
    }
  }
  return rows;
}

const fill = (text, row) => text.replace(/<([^>]+)>/g, (_, k) => row[k] ?? `<${k}>`);
const whole = (v) => Number.isSafeInteger(v);

/** One scenario row as a request of the protocol, or null when this replay does not carry it. */
function toRequest(step, row) {
  let m;
  const call = (function_, args) => ({ op: 'calendar.call', function: function_, profile: 'calendar', args });
  try {
    if ((m = /^the (?:<profile>|calendar) profile computes (<function>|[a-z-]+) of (.*)$/.exec(step))) {
      const f = m[1] === '<function>' ? row.function : m[1];
      const profile = /^the <profile>/.test(step) ? row.profile : 'calendar';
      if (profile !== 'calendar' || !(f in CALENDAR)) return null;
      return call(f, JSON.parse(fill(m[2], row).replace(/ with settings.*$/, '')));
    }
    if ((m = /^I request the length of month <month> in year <year>$/.exec(step))) {
      return row.profile === 'calendar' ? call('days-in-month', [Number(row.year), Number(row.month)]) : null;
    }
    if (/^I request the length of year <year>$/.test(step)) return row.profile === 'calendar' ? call('days-in-year', [Number(row.year)]) : null;
    if (/^I request all month lengths for year <year>$/.test(step)) return row.profile === 'calendar' ? call('days-in-all-months', [Number(row.year)]) : null;
    if (/^I request weekdays with <request>$/.test(step) && row.profile === 'calendar') {
      const dates = JSON.parse(row.request).civil_dates;
      return dates?.length === 1 ? call('weekday', [[dates[0].year, dates[0].month, dates[0].day]]) : null;
    }
  } catch {
    return null;
  }
  return null;
}

/** Runs the request with the package and gives the answer in the form of the protocol. */
function viaPackage(request) {
  const args = request.args.length === 1 && Array.isArray(request.args[0]) ? request.args[0] : request.args;
  try {
    return { completed: true, value: CALENDAR[request.function](...args) };
  } catch (error) {
    assert.ok(error instanceof dl.DatelogicError, `a plain error escaped: ${error}`);
    return { completed: false };
  }
}

const FAMILIES = ['calendar', 'calendar-lengths', 'leap-years', 'weekdays', 'epoch', 'calendar-checks', 'year-day-conversions', 'nth-weekdays', 'day-ordinal'];

test('at least 300 scenarios of spec/features/ give the result of Rust', () => {
  let total = 0;
  const families = [];
  for (const family of FAMILIES) {
    const requests = [];
    for (const path of featureFiles(family)) {
      for (const { step, row } of outlines(path)) {
        const request = toRequest(step, row);
        const plain = request && request.args.flat(2).every(whole);
        if (plain) requests.push(request);
      }
    }
    if (requests.length === 0) continue;
    const rust = rustAdapter(family, requests);
    requests.forEach((request, i) => {
      const got = viaPackage(request);
      assert.equal(got.completed, rust[i].completed, `${family}: ${JSON.stringify(request)} -> ${JSON.stringify(rust[i])}`);
      if (got.completed) assert.deepEqual(got.value, rust[i].value, `${family}: ${JSON.stringify(request)}`);
    });
    families.push(`${family}:${requests.length}`);
    total += requests.length;
  }
  console.log(`replayed ${total} scenarios (${families.join(' ')})`);
  assert.ok(total >= 300, `only ${total} scenarios replayed`);
  assert.ok(families.length >= 5, 'scenarios from at least five families');
});
