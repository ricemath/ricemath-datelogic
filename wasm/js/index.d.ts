// Types of @ricemath/datelogic. Written by tools/gen_wasm.py; do not edit.

/** A date-time as a plain object. `offsetSeconds` and `zoneIndex` are 0 for UTC. */
export interface DateTime {
  year: number; month: number; day: number; hour: number; minute: number; second: number;
  offsetSeconds: number; zoneIndex: number;
}
/** A date-time in: a plain object (the time fields can be left out), ISO text, or a `Date`. */
export type DateTimeInput = (Partial<DateTime> & { year: number }) | string | Date;
/** A difference between two dates. Fields that you leave out are 0. */
export interface Difference {
  years?: number; months?: number; weeks?: number; days?: number;
  hours?: number; minutes?: number; seconds?: number;
}
/** The error of every function when the library rejects the input. */
export class DatelogicError extends Error {
  /** The kind of the error, for example `"error"` or `"invalid-utf8"`. */
  readonly kind: string;
  /** The name of the argument that caused the error, or `null`. */
  readonly argument: string | null;
  /** The number of the reason that the library gave, or 0. */
  readonly reason: number;
}
/** A handle of the library. Call `free()` when you do not need it. */
export interface Handle { free(): void; }
export interface SettingsHandle extends Handle { readonly type: "settings"; }
export interface RecurrenceHandle extends Handle { readonly type: "recurrence"; }
export interface DatevalueHandle extends Handle { readonly type: "datevalue"; }
export interface BusinessCalendarHandle extends Handle { readonly type: "business_calendar"; }
/** Settings in the way of the language. */
export interface SettingsOptions {
  language?: string;
  dateOrder?: "month-first" | "day-first";
  holidays?: { date: string; name: string }[];
  workingDay?: { start: string; end: string };
}
/** Makes a settings handle from plain options. */
export function createSettings(options?: SettingsOptions): SettingsHandle;
/** Gives a plain date-time object from a JavaScript `Date` (UTC). */
export function fromDate(date: Date): DateTime;
/** Gives a JavaScript `Date` from a date-time (the offset is applied). */
export function toDate(value: DateTimeInput): Date;
/** Gives ISO text `YYYY-MM-DDTHH:MM:SS` (plus the offset) from a date-time. */
export function toIso(value: DateTimeInput): string;
/** Gives a date-time from ISO text. */
export function fromIso(text: string): DateTime;
/** The names of all functions that the package exports from the C library. */
export const functionNames: readonly string[];
export function calendarIsLeapYear(year: number | bigint): number;
export function calendarDaysInYear(year: number | bigint): number;
export function calendarDaysInMonth(year: number | bigint, month: number | bigint): number;
export function calendarDayNumber(year: number | bigint, month: number | bigint, day: number | bigint): number;
export function calendarDateOfDayNumber(number: number | bigint): DateTime;
export function calendarDaysInAllMonths(year: number | bigint): number[];
export function calendarExpandShortYear(twoDigits: number | bigint, currentYear: number | bigint): number;
export function calendarDateOfOrdinal(year: number | bigint, ordinal: number | bigint): { month: number, day: number };
export function calendarNthWeekday(year: number | bigint, n: number | bigint, weekdayNumber: number | bigint, month: number | bigint): { found: number, value: DateTime };
export function calendarWeekday(year: number | bigint, month: number | bigint, day: number | bigint): number;
export function calendarEpochSeconds(value: DateTimeInput): number;
export function calendarCivilFromEpoch(seconds: number | bigint): DateTime;
export function calendarIsValidDateTime(value: DateTimeInput): number;
export function calendarIsValidClock(hour: number | bigint, minute: number | bigint, second: number | bigint): number;
export function calendarDayOfYear(year: number | bigint, month: number | bigint, day: number | bigint): number;
export function compareCompareFields(left: number[], right: number[]): number;
export function weekWeeksInYear(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, year: number | bigint): number;
export function weekWeekPair(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, year: number | bigint, month: number | bigint, day: number | bigint): { weekYear: number, week: number };
export function weekWeekStart(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, weekYear: number | bigint, week: number | bigint): DateTime;
export function arithmeticAddFields(value: DateTimeInput, difference: Difference, subtract: number | boolean): DateTime;
export function instantParseShownUtc(text: string): DateTime;
export function instantFormatShownUtc(value: DateTimeInput): string;
export function settingsContextNew(): SettingsHandle;
export function settingsContextFree(handle: SettingsHandle): void;
export function settingsSetLanguage(handle: SettingsHandle, text: string): void;
export function settingsSetDateOrder(handle: SettingsHandle, usOrder: number | boolean): void;
export function settingsContextAddHoliday(handle: SettingsHandle, date: string, name: string): void;
export function settingsSetWorkingDay(handle: SettingsHandle, startSeconds: number | boolean, endSeconds: number | boolean): void;
export function parseParseDateText(handle: SettingsHandle, text: string, today: DateTimeInput | undefined): DateTime;
export function formatRender(handle: SettingsHandle, value: DateTimeInput, pattern: string): string;
export function workingStep(handle: SettingsHandle, value: DateTimeInput, days: number | bigint, backward: number | boolean): DateTime;
export function recurrenceRecurrenceNew(): RecurrenceHandle;
export function recurrenceRecurrenceFree(handle: RecurrenceHandle): void;
export function recurrenceRecurrenceSetFrequency(handle: RecurrenceHandle, settings: SettingsHandle, now: DateTimeInput | undefined, text: string): void;
export function recurrenceSetAnchor(handle: RecurrenceHandle, value: DateTimeInput): void;
export function recurrenceSetLower(handle: RecurrenceHandle, value: DateTimeInput): void;
export function recurrenceSetUpper(handle: RecurrenceHandle, value: DateTimeInput): void;
export function recurrenceRecurrenceDates(handle: RecurrenceHandle, settings: SettingsHandle, now: DateTimeInput | undefined, low: DateTimeInput, high: DateTimeInput): DateTime[];
export function workingIsWorkingTime(handle: SettingsHandle, value: DateTimeInput): number;
export function workingNearest(handle: SettingsHandle, value: DateTimeInput, later: number | boolean): DateTime;
export function businessArithAddBusinessIn(handle: SettingsHandle, value: DateTimeInput, difference: Difference, kind: number | boolean, subtract: number | boolean, dayStart: number | bigint, daySeconds: number | bigint, weekDays: number | bigint): DateTime;
export function businessArithInvertBusinessIn(handle: SettingsHandle, value: DateTimeInput, difference: Difference, kind: number | boolean, dayStart: number | bigint, daySeconds: number | bigint, weekDays: number | bigint): DateTime;
export function edgeCalendarCivilFields(text: string): DateTime;
export function edgeCalendarWeekdayName(number: number | bigint): string;
export function edgeCalendarWeekdayNumber(name: string): number;
export function edgeCalendarShown(value: DateTimeInput, withClock: number | boolean): string;
export function edgeCalendarOrdinalDate(year: number | bigint, day: number): { value: DateTime, found: number, hasFraction: number };
export function edgeCalendarNumberedDay(number: number | bigint): { value: DateTime, found: number };
export function edgeCalendarNumberedWeekday(year: number | bigint, month: number | bigint, weekday: number | bigint, occurrence: number | bigint): { value: DateTime, found: number };
export function edgeCalendarWeekText(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, value: DateTimeInput): string;
export function edgeCalendarWeekStartFields(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, year: number | bigint, week: number | bigint): DateTime;
export function weekWeekoneruleParse(text: string): { kind: number, n: number };
export function weekWeekrulesWeekYearStartNumber(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, year: number | bigint): number;
export function weekWeekrulesWeekYearStart(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, year: number | bigint): DateTime;
export function weekWeekrulesWeekInCalendarYear(firstWeekday: number | boolean, ruleKind: number | boolean, ruleN: number | boolean, year: number | bigint, month: number | bigint, day: number | bigint): number;
export function arithmeticAddInterval(value: DateTimeInput, difference: Difference, kind: number | boolean, subtract: number | boolean): DateTime;
export function arithmeticInvertInterval(value: DateTimeInput, difference: Difference, kind: number | boolean): DateTime;
export function arithmeticAddBusiness(value: DateTimeInput, difference: Difference, kind: number | boolean, subtract: number | boolean, dayStart: number | bigint, daySeconds: number | bigint, weekDays: number | bigint): DateTime;
export function arithmeticInvertBusiness(value: DateTimeInput, difference: Difference, kind: number | boolean, dayStart: number | bigint, daySeconds: number | bigint, weekDays: number | bigint): DateTime;
export function arithmeticCalcmodeFromName(name: string): number;
export function arithmeticDifference(from: DateTimeInput, to: DateTimeInput, calcMode: number | boolean, dayStart: number | bigint, daySeconds: number | bigint, weekDays: number | bigint): { value: Difference, mode: number };
export function arithmeticCheckSize(difference: Difference, kind: number | boolean): void;
export function arithmeticRangeInterrupts(difference: Difference, kind: number | boolean, subtract: number | boolean): number;
export function arithmeticCivil(functionName: string, left: string, right: string, subtract: number | boolean): string;
export function compareCompareDurations(left: Difference, right: Difference, mode: number | boolean, kind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): number;
export function compareCompareTexts(left: string, right: string, settings: SettingsHandle): number;
export function intervalCalcFromName(name: string): number;
export function intervalModeName(mode: number | boolean): string;
export function intervalKindName(kind: number | boolean): string;
export function intervalKindFromName(name: string): number;
export function intervalIntervalFieldText(difference: Difference, mode: number | boolean, kind: number | boolean): string;
export function intervalIntervalText(difference: Difference, mode: number | boolean, kind: number | boolean): string;
export function intervalIntervalTextCarry(difference: Difference, mode: number | boolean, kind: number | boolean): string;
export function intervalIntervalNormalized(difference: Difference, mode: number | boolean, kind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): Difference;
export function intervalIntervalLengthSeconds(difference: Difference, mode: number | boolean, kind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): number;
export function intervalIntervalConvert(difference: Difference, mode: number | boolean, kind: number | boolean, toKind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): { value: Difference, kind: number };
export function intervalIntervalCombine(left: Difference, right: Difference, mode: number | boolean, kind: number | boolean, subtract: number | boolean, normalize: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): Difference;
export function intervalIntervalCompare(left: Difference, right: Difference, mode: number | boolean, kind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): number;
export function intervalIntervalRender(difference: Difference, mode: number | boolean, kind: number | boolean, pattern: string, daySeconds: number | bigint, weekDays: number | bigint): string;
export function intervalIntervalRenderWith(difference: Difference, mode: number | boolean, kind: number | boolean, pattern: string, daySeconds: number | bigint, weekDays: number | bigint, calc: number | boolean, decimals: number): string;
export function intervalIntervalParse(text: string, modeWord: string, noNormalize: number | boolean, kind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint): { value: Difference, mode: number, kind: number };
export function intervalIntervalParseWords(text: string, modeWord: string, noNormalize: number | boolean, kind: number | boolean, daySeconds: number | bigint, weekDays: number | bigint, settings: SettingsHandle): { value: Difference, mode: number, kind: number };
export function dateSetDatevalueFromCivil(zone: string, fields: DateTimeInput, preferDst: number | boolean): DatevalueHandle;
export function dateSetDatevalueFromUtc(zone: string, utc: number | bigint): DatevalueHandle;
export function dateSetDatevalueInZone(handle: DatevalueHandle, zone: string): DatevalueHandle;
export function dateSetDatevalueWithField(handle: DatevalueHandle, field: string, value: number | bigint, hasFlag: number | boolean, flag: number | bigint): DatevalueHandle;
export function dateSetDatevalueWithFieldText(handle: DatevalueHandle, field: string, value: number | bigint, hasFlag: number | boolean, flag: number | bigint): DatevalueHandle;
export function dateSetDatevalueFree(handle: DatevalueHandle): void;
export function dateSetDatevalueZone(handle: DatevalueHandle): string;
export function dateSetDatevalueCompact(handle: DatevalueHandle): string;
export function dateSetDatevalueFields(handle: DatevalueHandle): DateTime;
export function dateSetDatevalueUtcFields(handle: DatevalueHandle): DateTime;
export function dateSetDatevalueEpochSeconds(handle: DatevalueHandle): number;
export function dateSetDatevalueFieldsIn(handle: DatevalueHandle, zone: string): DateTime;
export function businessCalendarNew(settings: SettingsHandle, now: DateTimeInput | undefined): BusinessCalendarHandle;
export function businessCalendarFree(handle: BusinessCalendarHandle): void;
export function businessCalendarHours(handle: BusinessCalendarHandle): { start: number, end: number };
export function businessCalendarLen(handle: BusinessCalendarHandle): number;
export function businessCalendarIsEmpty(handle: BusinessCalendarHandle): number;
export function businessCalendarList(handle: BusinessCalendarHandle, year: number | bigint): string;
export function businessCalendarLabelsOn(handle: BusinessCalendarHandle, value: DateTimeInput): string;
export function businessCalendarIsWorkingDay(handle: BusinessCalendarHandle, value: DateTimeInput): number;
export function businessCalendarIsWorkingMoment(handle: BusinessCalendarHandle, value: DateTimeInput, checkTime: number | boolean): number;
export function businessCalendarNext(handle: BusinessCalendarHandle, value: DateTimeInput, offset: number, checkTime: number | boolean): DateTime;
export function businessCalendarPrevious(handle: BusinessCalendarHandle, value: DateTimeInput, offset: number, checkTime: number | boolean): DateTime;
export function businessCalendarNearest(handle: BusinessCalendarHandle, value: DateTimeInput, later: number | boolean): DateTime;
export function errorErrorFromCode(code: string): number;
export function encodingIsKnown(name: string): number;
export function encodingDecode(name: string, bytes: string): string;
export function encodingAutoCandidates(language: string): string;
export function languageWordtableMonthOf(language: string, word: string): number;
export function languageWordtableWeekdayOf(language: string, word: string): number;
export function languageWordtableOrdinal(language: string, number: number | bigint): string;
export function languageWordtableToEnglish(language: string, text: string, names: number | boolean): string;
export function navigationWeekdayFromText(language: string, text: string): number;
export function navigationUtcSeconds(zone: string, local: DateTimeInput): number;
export function suppliedDateTextFlags(text: string): number;
export function suppliedTimeTextFlags(text: string): number;
export function parseShortYear(twoDigits: number | bigint, ruleKind: number | boolean, ruleN: number | boolean, currentYear: number | bigint): number;
export function parseParseIsoDate(text: string, today: DateTimeInput | undefined, ruleKind: number | boolean, ruleN: number | boolean): DateTime;
export function parseTextReadTimeText(text: string): number;
export function patternParseWithPattern(handle: SettingsHandle, pattern: string, text: string): { utc: number, offset: number };
export function recurrenceRecurrenceFrequencyText(handle: RecurrenceHandle): string;
export function recurrenceRecurrenceDescribe(handle: RecurrenceHandle): string;
export function recurrenceRecurrenceModifierText(handle: RecurrenceHandle): string;
export function recurrenceRecurrenceNth(handle: RecurrenceHandle, settings: SettingsHandle, now: DateTimeInput | undefined, n: number | bigint): { value: DateTime, found: number };
export function recurrenceFrequencyParse(text: string): void;
export function recurrenceFrequencyText(text: string): string;
export function recurrenceFrequencyIsFixedDate(text: string): number;
export function recurrenceShown(value: DateTimeInput): string;
export function settingsContextGet(handle: SettingsHandle, name: string): string;
export function settingsContextFirstWeekday(handle: SettingsHandle): number;
export function settingsContextUsOrder(handle: SettingsHandle): number;
export function settingsContextAllHours(handle: SettingsHandle): number;
export function settingsContextNearestPrefersLater(handle: SettingsHandle): number;
export function zoneEventsSecondsOf(value: DateTimeInput): number;
export function zoneEventsFieldsFrom(seconds: number | bigint): DateTime;
export function textSessionShown(value: DateTimeInput): string;
