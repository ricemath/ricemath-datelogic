// Scenario replay: scenarios of spec/features/ are read in place, turned into calls of the host test
// program (the core code of the add-in), and each result is compared with the result of the Rust adapter.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { featureFiles, readFileSync, rustAdapter, hostCall, fromSerial } from './helpers.mjs';

// The functions of protocol section 2.1 that the add-in carries: [function id, shape of the result].
// The date functions have a date number as result; Excel has no date before 1900-03-01.
const MAP = {
  'leap-year': ['calendar_is_leap_year', 'bool'],
  'days-in-year': ['calendar_days_in_year', 'num'],
  'days-in-month': ['calendar_days_in_month', 'num'],
  weekday: ['calendar_weekday', 'num'],
  'day-of-year': ['calendar_day_of_year', 'num'],
  'validate-time': ['calendar_is_valid_clock', 'bool'],
};
const CALENDAR = (f, args) => {
  if (f === 'epoch-seconds' && args.length === 1 && !Array.isArray(args[0])) return ['calendar_civil_from_epoch', 'date', args];
  if (f === 'day-number' && args.length === 1) return ['calendar_date_of_day_number', 'date', args];
  if (f === 'day-number') return ['calendar_day_number', 'num', args];
  if (f in MAP) return [MAP[f][0], MAP[f][1], args];
  return null;
};
const TEXT = {
  'leap-year': (a) => ['calendar_is_leap_year', 'bool', a],
  'days-in-year': (a) => ['calendar_days_in_year', 'num', a],
  'days-in-month': (a) => ['calendar_days_in_month', 'num', [a[1], a[0]]],
  weekday: (a) => ['calendar_weekday', 'num', [a[2], a[0], a[1]]],
  'day-of-year': (a) => ['calendar_day_of_year', 'num', [a[2], a[0], a[1]]],
};
const TEXT_YEAR = { 'leap-year': 0, 'days-in-year': 0, 'days-in-month': 1, weekday: 2, 'day-of-year': 2 };
const whole = (v) => Number.isSafeInteger(v);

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
      if (profile !== 'calendar' || CALENDAR(f, []) === null) return null;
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
      return CALENDAR(f, []) !== null ? call(f, JSON.parse(row.arguments)) : null;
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

/** Runs the request with the host program and gives the answer in the form of the protocol. */
function viaHost(request) {
  const args = request.args.length === 1 && Array.isArray(request.args[0]) ? request.args[0] : request.args;
  let plan;
  if (request.profile === 'text') {
    if (request.function === 'ordinal-suffix') plan = ['language_wordtable_ordinal', 'text', [`s:${request.language}`, ...args]];
    else plan = TEXT[request.function]?.(args);
  } else plan = CALENDAR(request.function, args);
  if (!plan) return null;
  const [id, shape, a] = plan;
  const out = hostCall(id, a);
  if (out.startsWith('e:')) return { completed: false, error: out };
  const body = out.slice(2);
  if (shape === 'bool') return { completed: true, value: body === '1' };
  if (shape === 'num') return { completed: true, value: Number(body) };
  if (shape === 'text') return { completed: true, value: body };
  return { completed: true, value: fromSerial(Number(body)) };
}

const FAMILIES = ['calendar', 'calendar-lengths', 'leap-years', 'weekdays', 'epoch', 'calendar-checks', 'year-day-conversions', 'nth-weekdays', 'day-ordinal'];

test('at least 300 scenarios of spec/features/ give the result of Rust', () => {
  let total = 0;
  const families = [];
  for (const family of FAMILIES) {
    const requests = [];
    const rows = [];
    for (const path of featureFiles(family)) {
      for (const { step, row } of outlines(path)) {
        const made = toRequests(step, row);
        if (made.length > 0 && made.every((r) => r.args.flat(2).every(whole))) {
          rows.push(made.length);
          requests.push(...made);
        }
      }
    }
    if (requests.length === 0) continue;
    const rust = rustAdapter(family, requests);
    let done = 0;
    requests.forEach((request, i) => {
      const got = viaHost(request);
      if (got === null) return;
      if (got.completed && got.value !== null && typeof got.value === 'object') {
        // A date number: Excel has no date before 1900-03-01, so the add-in gives #NUM! there.
        const [y] = rust[i].value ?? [];
        if (!rust[i].completed || !(y >= 1900 && y <= 9999)) return;
      } else if (!got.completed && /range/.test(got.error) && rust[i].completed) {
        return; // a date argument outside the range of Excel dates
      }
      assert.equal(got.completed, rust[i].completed, `${family}: ${JSON.stringify(request)} -> ${JSON.stringify(rust[i])} / ${got.error}`);
      const norm = (v) => (typeof v === 'boolean' ? Number(v) : v);
      if (got.completed) assert.deepEqual(norm(got.value), norm(rust[i].value), `${family}: ${JSON.stringify(request)}`);
      done += 1;
    });
    if (done > 0) families.push(`${family}:${done}`);
    total += done;
  }
  console.log(`replayed ${total} scenarios (${families.join(' ')})`);
  assert.ok(total >= 300, `only ${total} scenarios replayed`);
  assert.ok(families.length >= 5, 'scenarios from at least five families');
});
