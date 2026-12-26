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
  'date-of-ordinal': (y, n) => {
    const v = dl.calendarDateOfOrdinal(y, n);
    return [y, v.month, v.day];
  },
  'validate-time': (h, m, sec) => dl.calendarIsValidClock(h, m, sec),
  'epoch-seconds': (a, ...rest) => {
    if (rest.length === 0 && !Array.isArray(a)) {
      const v = dl.calendarCivilFromEpoch(a);
      return [v.year, v.month, v.day, v.hour, v.minute, v.second];
    }
    return dl.calendarEpochSeconds({ year: a, month: rest[0], day: rest[1], hour: rest[2], minute: rest[3], second: rest[4] });
  },
  'nth-weekday': (y, n, wd, month = 0) => {
    const r = dl.calendarNthWeekday(y, n, wd, month);
    return r.found ? [r.value.year, r.value.month, r.value.day] : null;
  },
  'day-number': (a, m, d) => {
    if (m === undefined) {
      const v = dl.calendarDateOfDayNumber(a);
      return [v.year, v.month, v.day];
    }
    return dl.calendarDayNumber(a, m, d);
  },
};

// The text profile takes month, day, year. A year of 100 or more is not a short year.
const TEXT = {
  'leap-year': CALENDAR['leap-year'],
  'days-in-year': CALENDAR['days-in-year'],
  'days-in-month': (m, y) => dl.calendarDaysInMonth(y, m),
  weekday: (m, d, y) => dl.calendarWeekday(y, m, d),
  'day-of-year': (m, d, y) => dl.calendarDayOfYear(y, m, d),
};
TEXT['ordinal-suffix'] = (day, language) => {
  try {
    return dl.languageWordtableOrdinal(language, day);
  } catch (error) {
    if (error instanceof dl.DatelogicError && error.kind === 'error') return null; // no ordinal for this day
    throw error;
  }
};
const TEXT_YEAR = { 'leap-year': 0, 'days-in-year': 0, 'days-in-month': 1, weekday: 2, 'day-of-year': 2 };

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

/** One scenario row as requests of the protocol, or [] when this replay does not carry it. */
function toRequests(step, row) {
  const one = toRequest(step, row);
  return one === null ? [] : Array.isArray(one) ? one : [one];
}

function toRequest(step, row) {
  let m;
  const call = (function_, args) => ({ op: 'calendar.call', function: function_, profile: 'calendar', args });
  try {
    if ((m = /^the (?:<profile>|calendar) profile computes (<function>|[a-z-]+) of (.*)$/.exec(step))) {
      const f = m[1] === '<function>' ? row.function : m[1];
      const profile = /^the <profile>/.test(step) ? row.profile : 'calendar';
      const args = JSON.parse(fill(m[2], row).replace(/ with settings.*$/, ''));
      if (/ with settings/.test(m[2])) return null;
      if (profile === 'text' && f in TEXT && Number.isInteger(args[TEXT_YEAR[f]]) && args[TEXT_YEAR[f]] >= 100) {
        return { op: 'calendar.call', function: f, profile, args };
      }
      if (profile !== 'calendar' || !(f in CALENDAR)) return null;
      return call(f, args);
    }
    if ((m = /^I request the length of month <month> in year <year>$/.exec(step))) {
      return row.profile === 'calendar' ? call('days-in-month', [Number(row.year), Number(row.month)]) : null;
    }
    if (/^I request the length of year <year>$/.test(step)) return row.profile === 'calendar' ? call('days-in-year', [Number(row.year)]) : null;
    if (/^I request all month lengths for year <year>$/.test(step)) return row.profile === 'calendar' ? call('days-in-all-months', [Number(row.year)]) : null;
    if (/^I request weekdays with <request>$/.test(step) && ['calendar', 'text'].includes(row.profile)) {
      const dates = JSON.parse(row.request).civil_dates;
      if (row.profile === 'text') {
        return dates?.filter((d) => d.year >= 100).length === dates?.length
          ? dates.map((d) => ({ op: 'calendar.call', function: 'weekday', profile: 'text', args: [d.month, d.day, d.year] })) : null;
      }
      return dates?.map((d) => call('weekday', [[d.year, d.month, d.day]])) ?? null;
    }
    if (/^I perform <operation> with arguments <arguments>$/.test(step) && row.profile === 'calendar') {
      const f = row.operation.replace(/^calendar\./, '');
      return f in CALENDAR ? call(f, JSON.parse(row.arguments)) : null;
    }
    if (/^I ask for the weekday of civil date "<date>"$/.test(step)) {
      return call('weekday', [row.date.split('-').map(Number)]);
    }
    if (/^I request localized ordinal text for day-of-month <day>$/.test(step) && row.language && /^\d+$/.test(row.day)) {
      return { op: 'calendar.call', function: 'ordinal-suffix', profile: 'text', args: [Number(row.day)], language: row.language };
    }
    if (/^I count the calendar days in month <month> of year <year>$/.test(step)) return call('days-in-month', [Number(row.year), Number(row.month)]);
    if (/^I count the calendar days in year <year>$/.test(step)) return call('days-in-year', [Number(row.year)]);
    if (/^I request an ordinal weekday with <request>$/.test(step)) {
      const f = JSON.parse(row.request).fields;
      const v = (k) => (f?.[k]?.type === 'number' ? f[k].value : undefined);
      if (v('year') === undefined || v('occurrence') === undefined || v('weekday') === undefined) return null;
      return call('nth-weekday', [v('year'), v('occurrence'), v('weekday'), ...(v('month') === undefined ? [] : [v('month')])]);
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
    const table = request.profile === 'text' ? TEXT : CALENDAR;
    return { completed: true, value: table[request.function](...args, ...(request.language ? [request.language] : [])) };
  } catch (error) {
    assert.ok(error instanceof dl.DatelogicError, `a plain error escaped: ${error}`);
    return { completed: false };
  }
}

const FAMILIES = ['calendar', 'calendar-lengths', 'leap-years', 'weekdays', 'epoch', 'calendar-checks', 'year-day-conversions', 'nth-weekdays', 'day-ordinal'];

test('at least 300 scenarios of spec/features/ give the result of Rust', () => {
  let total = 0;
  let rows = 0;
  const families = [];
  for (const family of FAMILIES) {
    const requests = [];
    for (const path of featureFiles(family)) {
      for (const { step, row } of outlines(path)) {
        const made = toRequests(step, row);
        if (made.length > 0 && made.every((r) => r.args.flat(2).every(whole))) {
          requests.push(...made);
          rows += 1;
        }
      }
    }
    if (requests.length === 0) continue;
    const rust = rustAdapter(family, requests);
    requests.forEach((request, i) => {
      const got = viaPackage(request);
      assert.equal(got.completed, rust[i].completed, `${family}: ${JSON.stringify(request)} -> ${JSON.stringify(rust[i])}`);
      if (got.completed) assert.deepEqual(got.value, rust[i].value, `${family}: ${JSON.stringify(request)}`);
    });
    families.push(`${family}:${rows - total}`);
    total = rows;
  }
  console.log(`replayed ${total} scenarios (${families.join(' ')})`);
  assert.ok(total >= 300, `only ${total} scenarios replayed`);
  assert.ok(families.length >= 5, 'scenarios from at least five families');
});
