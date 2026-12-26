// Checked by tsc with `strict` (tools/check_wasm.sh). It is not run.
import * as dl from '../index.js';

const exported: unknown[] = [];
const days: number = dl.calendarDaysInMonth(2040, 2);
const all: number[] = dl.calendarDaysInAllMonths(2040);
const settings: dl.SettingsHandle = dl.createSettings({ language: 'French', dateOrder: 'day-first' });
const date: dl.DateTime = dl.parseParseDateText(settings, '1 mars 2040', new Date());
const text: string = dl.formatRender(settings, date, '%d');
const next: dl.DateTime = dl.arithmeticAddFields('2040-01-31', { months: 1 }, false);
const iso: string = dl.toIso(next);
const when: Date = dl.toDate(date);
try {
  dl.calendarWeekday(2040, 1, 1);
} catch (error) {
  if (error instanceof dl.DatelogicError) {
    const kind: string = error.kind;
    const argument: string | null = error.argument;
    exported.push(kind, argument, error.reason);
  }
}
settings.free();
exported.push(days, all, text, iso, when);
// @ts-expect-error a text is not a year
dl.calendarIsLeapYear('2040');
