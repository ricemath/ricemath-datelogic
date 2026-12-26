# @ricemath/datelogic

This package gives you date logic in JavaScript and TypeScript. It reads dates in many languages,
adds and subtracts intervals, counts business days, lists recurring dates and converts weekdays and
week numbers. The work is done by the Rust library `ricemath-datelogic`, compiled to WebAssembly.
The package has no date logic of its own.

It needs Node 22 or newer. The names are in camelCase.

## Install from the source folder

You need the Rust toolchain with the target `wasm32-unknown-unknown`, Node 22 and `npm`.

1. In the source folder, run `tools/build_wasm.sh`. It builds the module and copies it to `wasm/js/`.
2. In your project, run `npm install /path/to/source/wasm/js`.
3. Import the package: `import * as datelogic from '@ricemath/datelogic'`.

## Example

```js
import {
  createSettings, parseParseDateText, formatRender, arithmeticAddFields,
  calendarDaysInMonth, toIso, DatelogicError,
} from '@ricemath/datelogic';

const settings = createSettings({ language: 'French', dateOrder: 'day-first' });
const date = parseParseDateText(settings, '1 mars 2040', '2040-02-28T10:20:30');
console.log(formatRender(settings, date, '%A %d %B %Y'));
console.log(toIso(arithmeticAddFields(date, { months: 1, days: 2 }, false)));
console.log(calendarDaysInMonth(2040, 2));
try {
  calendarDaysInMonth(2040, 13);
} catch (error) {
  console.log(error instanceof DatelogicError, error.kind, error.reason > 0);
}
settings.free();
```

Output:

```text
jeudi 01 mars 2040
2040-04-03T00:00:00Z
29
true error true
```

## Values

- A date-time is a plain object: `{ year, month, day, hour, minute, second, offsetSeconds, zoneIndex }`.
  When you give a date-time, you can leave out the time fields (they are 0), or give ISO text
  such as `'2040-02-29T16:05:09+01:00'`, or a JavaScript `Date` (read as UTC).
- A difference is a plain object `{ years, months, weeks, days, hours, minutes, seconds }`. A field
  that you leave out is 0.
- `fromDate(date)` and `toDate(value)` convert to and from a JavaScript `Date`.
  `fromIso(text)` and `toIso(value)` convert to and from ISO text.
- Whole numbers are JavaScript numbers (or `bigint`). Text is a JavaScript string.
- A function with more than one result gives an object. For example `calendarDateOfOrdinal(2040, 60)`
  gives `{ month: 2, day: 29 }`. A function with one result gives that result.

## Settings

Make settings with `createSettings(options)`. All options are optional:

- `language`: the name or code of a language, for example `'French'`.
- `dateOrder`: `'month-first'` or `'day-first'`, for dates such as `1/2/2040`.
- `holidays`: a list of `{ date, name }`.
- `workingDay`: `{ start: '09:00', end: '17:00' }`.

The result is a handle. Call `handle.free()` when you do not need it. A handle that you freed gives
an error when you use it.

## The present time

The library does not read a clock. A function that needs the present time takes it as an argument
(`now` or `today`). When you leave it out, the package takes the clock of the system (`new Date()`).
Give the argument when you need a fixed time.

## Errors

A function that cannot do its work throws a `DatelogicError`. It has three members:

- `kind`: `'error'` when the library rejects the input, `'invalid-type'` when an argument has the
  wrong type or is missing, `'invalid-arguments'` for too many arguments, `'freed-handle'` for a
  handle that you freed, `'invalid-date-text'` for ISO text that is not valid, and `'null-pointer'`,
  `'invalid-utf8'` or `'panic'` for a fault of the module.
- `argument`: the name of the argument that caused the error. It is `null` when the library does not
  say which argument it is and the function has more than one.
- `reason`: the number of the reason that the library gave, or 0 when the package found the error.

The process does not stop. You can call the next function.

## Functions

Each function takes the inputs in the order that the list shows. `now` and `today` can be left out.
Every input that is a date-time takes an object, ISO text or a `Date`. The list of functions that
come from the Rust library, with the Rust function of each, is in `docs/language-surface.md` of the
source folder. Functions that have no entry here have a reason on that page.

- `calendarIsLeapYear(year)`: gives value.
- `calendarDaysInYear(year)`: gives value.
- `calendarDaysInMonth(year, month)`: gives value.
- `calendarDayNumber(year, month, day)`: gives value.
- `calendarDateOfDayNumber(number)`: gives value.
- `calendarDaysInAllMonths(year)`: gives value.
- `calendarExpandShortYear(twoDigits, currentYear)`: gives value.
- `calendarDateOfOrdinal(year, ordinal)`: gives { month, day }.
- `calendarNthWeekday(year, n, weekdayNumber, month)`: gives { found, value }.
- `calendarWeekday(year, month, day)`: gives value.
- `calendarEpochSeconds(value)`: gives value.
- `calendarCivilFromEpoch(seconds)`: gives value.
- `calendarIsValidDateTime(value)`: gives value.
- `calendarIsValidClock(hour, minute, second)`: gives value.
- `calendarDayOfYear(year, month, day)`: gives value.
- `compareCompareFields(left, right)`: gives value.
- `weekWeeksInYear(firstWeekday, ruleKind, ruleN, year)`: gives value.
- `weekWeekPair(firstWeekday, ruleKind, ruleN, year, month, day)`: gives { weekYear, week }.
- `weekWeekStart(firstWeekday, ruleKind, ruleN, weekYear, week)`: gives value.
- `arithmeticAddFields(value, difference, subtract)`: gives value.
- `instantParseShownUtc(text)`: gives value.
- `instantFormatShownUtc(value)`: gives text.
- `settingsContextNew()`: gives a handle.
- `settingsContextFree(handle)`: gives nothing.
- `settingsSetLanguage(handle, text)`: gives nothing.
- `settingsSetDateOrder(handle, usOrder)`: gives nothing.
- `settingsContextAddHoliday(handle, date, name)`: gives nothing.
- `settingsSetWorkingDay(handle, startSeconds, endSeconds)`: gives nothing.
- `parseParseDateText(handle, text, today)`: gives value.
- `formatRender(handle, value, pattern)`: gives text.
- `workingStep(handle, value, days, backward)`: gives value.
- `recurrenceRecurrenceNew()`: gives a handle.
- `recurrenceRecurrenceFree(handle)`: gives nothing.
- `recurrenceRecurrenceSetFrequency(handle, settings, now, text)`: gives nothing.
- `recurrenceSetAnchor(handle, value)`: gives nothing.
- `recurrenceSetLower(handle, value)`: gives nothing.
- `recurrenceSetUpper(handle, value)`: gives nothing.
- `recurrenceRecurrenceDates(handle, settings, now, low, high)`: gives dates.
- `workingIsWorkingTime(handle, value)`: gives value.
- `workingNearest(handle, value, later)`: gives value.
- `businessArithAddBusinessIn(handle, value, difference, kind, subtract, dayStart, daySeconds, weekDays)`: gives value.
- `businessArithInvertBusinessIn(handle, value, difference, kind, dayStart, daySeconds, weekDays)`: gives value.
- `edgeCalendarCivilFields(text)`: gives value.
- `edgeCalendarWeekdayName(number)`: gives text.
- `edgeCalendarWeekdayNumber(name)`: gives value.
- `edgeCalendarShown(value, withClock)`: gives text.
- `edgeCalendarOrdinalDate(year, day)`: gives { value, found, hasFraction }.
- `edgeCalendarNumberedDay(number)`: gives { value, found }.
- `edgeCalendarNumberedWeekday(year, month, weekday, occurrence)`: gives { value, found }.
- `edgeCalendarWeekText(firstWeekday, ruleKind, ruleN, value)`: gives text.
- `edgeCalendarWeekStartFields(firstWeekday, ruleKind, ruleN, year, week)`: gives value.
- `weekWeekoneruleParse(text)`: gives { kind, n }.
- `weekWeekrulesWeekYearStartNumber(firstWeekday, ruleKind, ruleN, year)`: gives value.
- `weekWeekrulesWeekYearStart(firstWeekday, ruleKind, ruleN, year)`: gives value.
- `weekWeekrulesWeekInCalendarYear(firstWeekday, ruleKind, ruleN, year, month, day)`: gives value.
- `arithmeticAddInterval(value, difference, kind, subtract)`: gives value.
- `arithmeticInvertInterval(value, difference, kind)`: gives value.
- `arithmeticAddBusiness(value, difference, kind, subtract, dayStart, daySeconds, weekDays)`: gives value.
- `arithmeticInvertBusiness(value, difference, kind, dayStart, daySeconds, weekDays)`: gives value.
- `arithmeticCalcmodeFromName(name)`: gives value.
- `arithmeticDifference(from, to, calcMode, dayStart, daySeconds, weekDays)`: gives { value, mode }.
- `arithmeticCheckSize(difference, kind)`: gives nothing.
- `arithmeticRangeInterrupts(difference, kind, subtract)`: gives value.
- `arithmeticCivil(functionName, left, right, subtract)`: gives text.
- `compareCompareDurations(left, right, mode, kind, daySeconds, weekDays)`: gives value.
- `compareCompareTexts(left, right, settings)`: gives value.
- `intervalCalcFromName(name)`: gives value.
- `intervalModeName(mode)`: gives text.
- `intervalKindName(kind)`: gives text.
- `intervalKindFromName(name)`: gives value.
- `intervalIntervalFieldText(difference, mode, kind)`: gives text.
- `intervalIntervalText(difference, mode, kind)`: gives text.
- `intervalIntervalTextCarry(difference, mode, kind)`: gives text.
- `intervalIntervalNormalized(difference, mode, kind, daySeconds, weekDays)`: gives value.
- `intervalIntervalLengthSeconds(difference, mode, kind, daySeconds, weekDays)`: gives value.
- `intervalIntervalConvert(difference, mode, kind, toKind, daySeconds, weekDays)`: gives { value, kind }.
- `intervalIntervalCombine(left, right, mode, kind, subtract, normalize, daySeconds, weekDays)`: gives value.
- `intervalIntervalCompare(left, right, mode, kind, daySeconds, weekDays)`: gives value.
- `intervalIntervalRender(difference, mode, kind, pattern, daySeconds, weekDays)`: gives text.
- `intervalIntervalRenderWith(difference, mode, kind, pattern, daySeconds, weekDays, calc, decimals)`: gives text.
- `intervalIntervalParse(text, modeWord, noNormalize, kind, daySeconds, weekDays)`: gives { value, mode, kind }.
- `intervalIntervalParseWords(text, modeWord, noNormalize, kind, daySeconds, weekDays, settings)`: gives { value, mode, kind }.
- `dateSetDatevalueFromCivil(zone, fields, preferDst)`: gives a handle.
- `dateSetDatevalueFromUtc(zone, utc)`: gives a handle.
- `dateSetDatevalueInZone(handle, zone)`: gives a handle.
- `dateSetDatevalueWithField(handle, field, value, hasFlag, flag)`: gives a handle.
- `dateSetDatevalueWithFieldText(handle, field, value, hasFlag, flag)`: gives a handle.
- `dateSetDatevalueFree(handle)`: gives nothing.
- `dateSetDatevalueZone(handle)`: gives text.
- `dateSetDatevalueCompact(handle)`: gives text.
- `dateSetDatevalueFields(handle)`: gives value.
- `dateSetDatevalueUtcFields(handle)`: gives value.
- `dateSetDatevalueEpochSeconds(handle)`: gives value.
- `dateSetDatevalueFieldsIn(handle, zone)`: gives value.
- `businessCalendarNew(settings, now)`: gives a handle.
- `businessCalendarFree(handle)`: gives nothing.
- `businessCalendarHours(handle)`: gives { start, end }.
- `businessCalendarLen(handle)`: gives value.
- `businessCalendarIsEmpty(handle)`: gives value.
- `businessCalendarList(handle, year)`: gives text.
- `businessCalendarLabelsOn(handle, value)`: gives text.
- `businessCalendarIsWorkingDay(handle, value)`: gives value.
- `businessCalendarIsWorkingMoment(handle, value, checkTime)`: gives value.
- `businessCalendarNext(handle, value, offset, checkTime)`: gives value.
- `businessCalendarPrevious(handle, value, offset, checkTime)`: gives value.
- `businessCalendarNearest(handle, value, later)`: gives value.
- `errorErrorFromCode(code)`: gives value.
- `encodingIsKnown(name)`: gives value.
- `encodingDecode(name, bytes)`: gives text.
- `encodingAutoCandidates(language)`: gives text.
- `languageWordtableMonthOf(language, word)`: gives value.
- `languageWordtableWeekdayOf(language, word)`: gives value.
- `languageWordtableOrdinal(language, number)`: gives text.
- `languageWordtableToEnglish(language, text, names)`: gives text.
- `navigationWeekdayFromText(language, text)`: gives value.
- `navigationUtcSeconds(zone, local)`: gives value.
- `suppliedDateTextFlags(text)`: gives value.
- `suppliedTimeTextFlags(text)`: gives value.
- `parseShortYear(twoDigits, ruleKind, ruleN, currentYear)`: gives value.
- `parseParseIsoDate(text, today, ruleKind, ruleN)`: gives value.
- `parseTextReadTimeText(text)`: gives value.
- `patternParseWithPattern(handle, pattern, text)`: gives { utc, offset }.
- `recurrenceRecurrenceFrequencyText(handle)`: gives text.
- `recurrenceRecurrenceDescribe(handle)`: gives text.
- `recurrenceRecurrenceModifierText(handle)`: gives text.
- `recurrenceRecurrenceNth(handle, settings, now, n)`: gives { value, found }.
- `recurrenceFrequencyParse(text)`: gives nothing.
- `recurrenceFrequencyText(text)`: gives text.
- `recurrenceFrequencyIsFixedDate(text)`: gives value.
- `recurrenceShown(value)`: gives text.
- `settingsContextGet(handle, name)`: gives text.
- `settingsContextFirstWeekday(handle)`: gives value.
- `settingsContextUsOrder(handle)`: gives value.
- `settingsContextAllHours(handle)`: gives value.
- `settingsContextNearestPrefersLater(handle)`: gives value.
- `zoneEventsSecondsOf(value)`: gives value.
- `zoneEventsFieldsFrom(seconds)`: gives value.
- `textSessionShown(value)`: gives text.

## Release notes

- 0.1.0: first version. All functions of the C library. Conversion to and from `Date` and ISO text.
  Settings in plain options.
