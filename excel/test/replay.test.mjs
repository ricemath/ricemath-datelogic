// Scenario replay: scenarios of spec/features/ are read in place, turned into calls of the Excel
// functions, and each result is compared with the result that the Rust adapter gives for the same request.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ExcelError, invoke } from '../dist/functions.js';
import { featureFiles, readFileSync, rustAdapter } from '../../wasm/js/test/helpers.mjs';

/** The value of an Excel result as a flat list, or the value itself for one cell. */
function plain(result) {
  if (result instanceof ExcelError) throw result;
  return Array.isArray(result) ? result.flat() : result;
}
const num = (v) => (typeof v === 'boolean' ? Number(v) : v);

// Each function of protocol section 2.1 that the Excel package carries.
const CALENDAR = {
  'leap-year': (y) => plain(invoke('CALENDAR_IS_LEAP_YEAR', [y])),
  'days-in-year': (y) => plain(invoke('CALENDAR_DAYS_IN_YEAR', [y])),
  'days-in-month': (y, m) => plain(invoke('CALENDAR_DAYS_IN_MONTH', [y, m])),
  'days-in-all-months': (y) => plain(invoke('CALENDAR_DAYS_IN_ALL_MONTHS', [y])),
  weekday: (y, m, d) => plain(invoke('CALENDAR_WEEKDAY', [y, m, d])),
  'day-of-year': (y, m, d) => plain(invoke('CALENDAR_DAY_OF_YEAR', [y, m, d])),
  'date-of-ordinal': (y, n) => [y, ...plain(invoke('CALENDAR_DATE_OF_ORDINAL', [y, n]))],
  'validate-time': (h, m, s) => plain(invoke('CALENDAR_IS_VALID_CLOCK', [h, m, s])),
  'day-number': (a, m, d) => (m === undefined ? plain(invoke('CALENDAR_DATE_OF_DAY_NUMBER', [a])) : plain(invoke('CALENDAR_DAY_NUMBER', [a, m, d]))),
};
const TEXT = {
  ...CALENDAR,
  'days-in-month': (m, y) => CALENDAR['days-in-month'](y, m),
  weekday: (m, d, y) => CALENDAR.weekday(y, m, d),
  'day-of-year': (m, d, y) => CALENDAR['day-of-year'](y, m, d),
  'ordinal-suffix': (day, language) => plain(invoke('LANGUAGE_WORDTABLE_ORDINAL', [language, day])),
};
const TEXT_YEAR = { 'leap-year': 0, 'days-in-year': 0, 'days-in-month': 1, weekday: 2, 'day-of-year': 2 };

/** The rows of the Examples tables of a feature file, each with the When step of its outline. */
function outlines(path) {
  const rows = [];
  let step = null;
  let header = null;
  for (const raw of readFileSync(path, 'utf8').split('\n')) {
    const line = raw.trim();
    if (line.startsWith('Scenario Outline')) {
      step = null;
      header = null;
    }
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
const call = (function_, args) => ({ op: 'calendar.call', function: function_, profile: 'calendar', args });

/** One scenario row as requests of the protocol, or [] when this replay does not carry it. */
function toRequests(step, row) {
  let m;
  try {
    if ((m = /^the (?:<profile>|calendar) profile computes (<function>|[a-z-]+) of (.*)$/.exec(step))) {
      const f = m[1] === '<function>' ? row.function : m[1];
      const profile = /^the <profile>/.test(step) ? row.profile : 'calendar';
      if (/ with settings/.test(m[2])) return [];
      const args = JSON.parse(fill(m[2], row));
      if (profile === 'text' && f in TEXT_YEAR && Number.isInteger(args[TEXT_YEAR[f]]) && args[TEXT_YEAR[f]] >= 100) {
        return [{ op: 'calendar.call', function: f, profile, args }];
      }
      return profile === 'calendar' && f in CALENDAR ? [call(f, args)] : [];
    }
    if (/^I request the length of month <month> in year <year>$/.test(step)) {
      return row.profile === 'calendar' ? [call('days-in-month', [Number(row.year), Number(row.month)])] : [];
    }
    if (/^I request the length of year <year>$/.test(step)) return row.profile === 'calendar' ? [call('days-in-year', [Number(row.year)])] : [];
    if (/^I request all month lengths for year <year>$/.test(step)) {
      return row.profile === 'calendar' ? [call('days-in-all-months', [Number(row.year)])] : [];
    }
    if (/^I request weekdays with <request>$/.test(step) && row.profile === 'calendar') {
      return (JSON.parse(row.request).civil_dates ?? []).map((d) => call('weekday', [[d.year, d.month, d.day]]));
    }
    if (/^I perform <operation> with arguments <arguments>$/.test(step) && row.profile === 'calendar') {
      const f = row.operation.replace(/^calendar\./, '');
      return f in CALENDAR ? [call(f, JSON.parse(row.arguments))] : [];
    }
    if (/^I ask for the weekday of civil date "<date>"$/.test(step)) return [call('weekday', [row.date.split('-').map(Number)])];
    if (/^I request localized ordinal text for day-of-month <day>$/.test(step) && row.language && /^\d+$/.test(row.day)) {
      return [{ op: 'calendar.call', function: 'ordinal-suffix', profile: 'text', args: [Number(row.day)], language: row.language }];
    }
    if (/^I count the calendar days in month <month> of year <year>$/.test(step)) return [call('days-in-month', [Number(row.year), Number(row.month)])];
    if (/^I count the calendar days in year <year>$/.test(step)) return [call('days-in-year', [Number(row.year)])];
  } catch {
    return [];
  }
  return [];
}

/** Runs the request with the Excel functions and gives the answer in the form of the protocol. */
function viaExcel(request) {
  const args = request.args.length === 1 && Array.isArray(request.args[0]) ? request.args[0] : request.args;
  try {
    const table = request.profile === 'text' ? TEXT : CALENDAR;
    const value = table[request.function](...args, ...(request.language ? [request.language] : []));
    return { completed: true, value: Array.isArray(value) ? value.map(num) : num(value) };
  } catch (error) {
    assert.ok(error instanceof ExcelError, `a plain error escaped: ${error}`);
    return { completed: false };
  }
}

const FAMILIES = ['calendar', 'calendar-lengths', 'leap-years', 'weekdays', 'epoch', 'calendar-checks', 'year-day-conversions', 'nth-weekdays', 'day-ordinal'];

test('at least 300 scenarios of spec/features/ give the result of Rust', () => {
  let total = 0;
  const families = [];
  for (const family of FAMILIES) {
    const requests = [];
    const carried = (r) => !(r.function === 'day-number' && r.args.length === 1); // the answer is a date before 1900
    for (const path of featureFiles(family)) {
      for (const { step, row } of outlines(path)) {
        const made = toRequests(step, row).filter(carried);
        if (made.length > 0 && made.every((r) => r.args.flat(2).every((v) => Number.isSafeInteger(v)))) {
          requests.push(...made);
        }
      }
    }
    if (requests.length === 0) continue;
    const rust = rustAdapter(family, requests);
    requests.forEach((request, i) => {
      const got = viaExcel(request);
      const want = rust[i];
      assert.equal(got.completed, want.completed, `${family}: ${JSON.stringify(request)} -> ${JSON.stringify(want)}`);
      if (got.completed) {
        const expected = Array.isArray(want.value) ? want.value.map(num) : num(want.value);
        assert.deepEqual(got.value, expected, `${family}: ${JSON.stringify(request)}`);
      }
    });
    families.push(`${family}:${requests.length}`);
    total += requests.length;
  }
  console.log(`replayed ${total} scenarios (${families.join(' ')})`);
  assert.ok(total >= 300, `only ${total} scenarios replayed`);
  assert.ok(families.length >= 5, 'scenarios from at least five families');
});
