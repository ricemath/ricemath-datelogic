# RICEMATH.DATELOGIC for Excel

This package gives Excel (Office.js) custom functions for date logic. The functions are in the
namespace `RICEMATH.DATELOGIC`. For example, `=RICEMATH.DATELOGIC.CALENDAR_DAYS_IN_MONTH(2040, 2)`
gives 29.

Each function calls the Rust library `ricemath-datelogic` through the WebAssembly package in
`wasm/js/`. The Excel package has no date logic of its own.

## What you must know about dates

- A date is an Excel date number, in and out. Number 1 is 1900-01-01. The fraction of the number is
  the time of the day.
- Excel has no date before 1900-01-01. A function that must give an earlier date gives `#NUM!`.
- Excel has the day 1900-02-29 (number 60), but that day did not exist. The package gives `#NUM!`
  for number 60.
- A cell has no time zone. All times are UTC.
- The present time is an input of the library. When you leave it out, the package takes the clock of
  the system.
- Settings (language, date order, working day, holidays) are one text input named `settings`. The
  text has parts that are separated by `;`, for example
  `language=de;order=day-first;workday=09:00-17:00;holiday=2040-12-25|Christmas`. You can leave
  it out.

## Install from the source folder

You need Node 22 or newer, Rust, and the tools `tsc`, `eslint` and `prettier`.

1. Build the WebAssembly module: `bash tools/build_wasm.sh`.
2. Compile the package: `cd excel && tsc -p tsconfig.json`. The compiled files are in `excel/dist/`.
3. Load `excel/manifest.xml` in Excel. The manifest names `functions.json` and the script
   `dist/register.js`. Serve the folder `excel/` at `https://localhost:3000/`.

To check the package, run `bash tools/check_excel.sh`.

The loader of `wasm/js/` reads the module file with Node. For Excel in a browser, a bundler must
replace that read.

## Example

This example runs in Node. It calls the functions with `invoke`.

```js
import { invoke } from '@ricemath/datelogic-excel';

console.log(invoke('CALENDAR_DAYS_IN_MONTH', [2040, 2]));
console.log(invoke('CALENDAR_WEEKDAY', [2040, 2, 29]));
console.log(invoke('CALENDAR_EPOCH_SECONDS', [45000]));
console.log(JSON.stringify(invoke('CALENDAR_DAYS_IN_MONTH', [[[2040], [2041]], 2])));
const error = invoke('CALENDAR_DAYS_IN_MONTH', [2040, 13]);
console.log(error.code, error.message);
```

Output:

```text
29
3
1678838400
[[29],[28]]
#NUM! CALENDAR_DAYS_IN_MONTH: argument one of year, month: error, reason 47
```

## How to read an error

A function gives an error in the cell. It does not stop Excel.

- `#VALUE!` means the input has the wrong kind. For example, text where a number is needed, a number
  with a fraction where a whole number is needed, or a missing input. The message names the
  argument, for example `argument year must be a whole number`.
- `#NUM!` means the library rejected the input. For example, month 13, or February 30. The message
  names the function and the argument. When the library cannot say which argument is wrong, the
  message names all inputs, for example `one of year, month`.
- A date number before 1900-01-01, number 60, or a date after 9999-12-31 gives `#NUM!`.

## Ranges

A range in an input of one value gives a range of results. All ranges in one call must have the same
shape. An input that takes a list of numbers takes a range as the list.

## Functions

Each function has the prefix `RICEMATH.DATELOGIC.`. The package carries each function of
`docs/language-surface.md` that a cell can hold. The page names the others with a reason. These
functions need a handle or a table that a cell cannot hold.

<!-- functions:start -->
| Function | Inputs | Result |
| --- | --- | --- |
| `RICEMATH.DATELOGIC.CALENDAR_IS_LEAP_YEAR` | `year` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_DAYS_IN_YEAR` | `year` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_DAYS_IN_MONTH` | `year` (a number), `month` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_DAY_NUMBER` | `year` (a number), `month` (a number), `day` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_DATE_OF_DAY_NUMBER` | `number` (a number) | an Excel date number |
| `RICEMATH.DATELOGIC.CALENDAR_DAYS_IN_ALL_MONTHS` | `year` (a number) | a row of numbers |
| `RICEMATH.DATELOGIC.CALENDAR_EXPAND_SHORT_YEAR` | `twoDigits` (a number), `currentYear` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_DATE_OF_ORDINAL` | `year` (a number), `ordinal` (a number) | a row: `month`, `day` |
| `RICEMATH.DATELOGIC.CALENDAR_NTH_WEEKDAY` | `year` (a number), `n` (a number), `weekdayNumber` (a number), `month` (a number) | a row: `found`, `value` |
| `RICEMATH.DATELOGIC.CALENDAR_WEEKDAY` | `year` (a number), `month` (a number), `day` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_EPOCH_SECONDS` | `value` (an Excel date number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_CIVIL_FROM_EPOCH` | `seconds` (a number) | an Excel date number |
| `RICEMATH.DATELOGIC.CALENDAR_IS_VALID_DATE_TIME` | `value` (an Excel date number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_IS_VALID_CLOCK` | `hour` (a number), `minute` (a number), `second` (a number) | a number |
| `RICEMATH.DATELOGIC.CALENDAR_DAY_OF_YEAR` | `year` (a number), `month` (a number), `day` (a number) | a number |
| `RICEMATH.DATELOGIC.COMPARE_COMPARE_FIELDS` | `left` (a range of numbers), `right` (a range of numbers) | a number |
| `RICEMATH.DATELOGIC.WEEK_WEEKS_IN_YEAR` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `year` (a number) | a number |
| `RICEMATH.DATELOGIC.WEEK_WEEK_PAIR` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `year` (a number), `month` (a number), `day` (a number) | a row: `weekYear`, `week` |
| `RICEMATH.DATELOGIC.WEEK_WEEK_START` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `weekYear` (a number), `week` (a number) | an Excel date number |
| `RICEMATH.DATELOGIC.INSTANT_PARSE_SHOWN_UTC` | `text` (text) | an Excel date number |
| `RICEMATH.DATELOGIC.INSTANT_FORMAT_SHOWN_UTC` | `value` (an Excel date number) | text |
| `RICEMATH.DATELOGIC.PARSE_PARSE_DATE_TEXT` | `text` (text), `settings` (settings text, can be left out), `today` (an Excel date number, can be left out) | an Excel date number |
| `RICEMATH.DATELOGIC.FORMAT_RENDER` | `value` (an Excel date number), `pattern` (text), `settings` (settings text, can be left out) | text |
| `RICEMATH.DATELOGIC.WORKING_STEP` | `value` (an Excel date number), `days` (a number), `backward` (a number), `settings` (settings text, can be left out) | an Excel date number |
| `RICEMATH.DATELOGIC.WORKING_IS_WORKING_TIME` | `value` (an Excel date number), `settings` (settings text, can be left out) | a number |
| `RICEMATH.DATELOGIC.WORKING_NEAREST` | `value` (an Excel date number), `later` (a number), `settings` (settings text, can be left out) | an Excel date number |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_CIVIL_FIELDS` | `text` (text) | an Excel date number |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_WEEKDAY_NAME` | `number` (a number) | text |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_WEEKDAY_NUMBER` | `name` (text) | a number |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_SHOWN` | `value` (an Excel date number), `withClock` (a number) | text |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_ORDINAL_DATE` | `year` (a number), `day` (a number) | a row: `value`, `found`, `hasFraction` |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_NUMBERED_DAY` | `number` (a number) | a row: `value`, `found` |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_NUMBERED_WEEKDAY` | `year` (a number), `month` (a number), `weekday` (a number), `occurrence` (a number) | a row: `value`, `found` |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_WEEK_TEXT` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `value` (an Excel date number) | text |
| `RICEMATH.DATELOGIC.EDGE_CALENDAR_WEEK_START_FIELDS` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `year` (a number), `week` (a number) | an Excel date number |
| `RICEMATH.DATELOGIC.WEEK_WEEKONERULE_PARSE` | `text` (text) | a row: `kind`, `n` |
| `RICEMATH.DATELOGIC.WEEK_WEEKRULES_WEEK_YEAR_START_NUMBER` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `year` (a number) | a number |
| `RICEMATH.DATELOGIC.WEEK_WEEKRULES_WEEK_YEAR_START` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `year` (a number) | an Excel date number |
| `RICEMATH.DATELOGIC.WEEK_WEEKRULES_WEEK_IN_CALENDAR_YEAR` | `firstWeekday` (a number), `ruleKind` (a number), `ruleN` (a number), `year` (a number), `month` (a number), `day` (a number) | a number |
| `RICEMATH.DATELOGIC.ARITHMETIC_CALCMODE_FROM_NAME` | `name` (text) | a number |
| `RICEMATH.DATELOGIC.ARITHMETIC_CIVIL` | `functionName` (text), `left` (text), `right` (text), `subtract` (a number) | text |
| `RICEMATH.DATELOGIC.COMPARE_COMPARE_TEXTS` | `left` (text), `right` (text), `settings` (settings text, can be left out) | a number |
| `RICEMATH.DATELOGIC.INTERVAL_CALC_FROM_NAME` | `name` (text) | a number |
| `RICEMATH.DATELOGIC.INTERVAL_MODE_NAME` | `mode` (a number) | text |
| `RICEMATH.DATELOGIC.INTERVAL_KIND_NAME` | `kind` (a number) | text |
| `RICEMATH.DATELOGIC.INTERVAL_KIND_FROM_NAME` | `name` (text) | a number |
| `RICEMATH.DATELOGIC.ERROR_ERROR_FROM_CODE` | `code` (text) | a number |
| `RICEMATH.DATELOGIC.ENCODING_IS_KNOWN` | `name` (text) | a number |
| `RICEMATH.DATELOGIC.ENCODING_DECODE` | `name` (text), `bytes` (text) | text |
| `RICEMATH.DATELOGIC.ENCODING_AUTO_CANDIDATES` | `language` (text) | text |
| `RICEMATH.DATELOGIC.LANGUAGE_WORDTABLE_MONTH_OF` | `language` (text), `word` (text) | a number |
| `RICEMATH.DATELOGIC.LANGUAGE_WORDTABLE_WEEKDAY_OF` | `language` (text), `word` (text) | a number |
| `RICEMATH.DATELOGIC.LANGUAGE_WORDTABLE_ORDINAL` | `language` (text), `number` (a number) | text |
| `RICEMATH.DATELOGIC.LANGUAGE_WORDTABLE_TO_ENGLISH` | `language` (text), `text` (text), `names` (a number) | text |
| `RICEMATH.DATELOGIC.NAVIGATION_WEEKDAY_FROM_TEXT` | `language` (text), `text` (text) | a number |
| `RICEMATH.DATELOGIC.NAVIGATION_UTC_SECONDS` | `zone` (text), `local` (an Excel date number) | a number |
| `RICEMATH.DATELOGIC.SUPPLIED_DATE_TEXT_FLAGS` | `text` (text) | a number |
| `RICEMATH.DATELOGIC.SUPPLIED_TIME_TEXT_FLAGS` | `text` (text) | a number |
| `RICEMATH.DATELOGIC.PARSE_SHORT_YEAR` | `twoDigits` (a number), `ruleKind` (a number), `ruleN` (a number), `currentYear` (a number) | a number |
| `RICEMATH.DATELOGIC.PARSE_PARSE_ISO_DATE` | `text` (text), `ruleKind` (a number), `ruleN` (a number), `today` (an Excel date number, can be left out) | an Excel date number |
| `RICEMATH.DATELOGIC.PARSE_TEXT_READ_TIME_TEXT` | `text` (text) | a number |
| `RICEMATH.DATELOGIC.PATTERN_PARSE_WITH_PATTERN` | `pattern` (text), `text` (text), `settings` (settings text, can be left out) | a row: `utc`, `offset` |
| `RICEMATH.DATELOGIC.RECURRENCE_FREQUENCY_TEXT` | `text` (text) | text |
| `RICEMATH.DATELOGIC.RECURRENCE_FREQUENCY_IS_FIXED_DATE` | `text` (text) | a number |
| `RICEMATH.DATELOGIC.RECURRENCE_SHOWN` | `value` (an Excel date number) | text |
| `RICEMATH.DATELOGIC.SETTINGS_CONTEXT_GET` | `name` (text), `settings` (settings text, can be left out) | text |
| `RICEMATH.DATELOGIC.SETTINGS_CONTEXT_FIRST_WEEKDAY` | `settings` (settings text, can be left out) | a number |
| `RICEMATH.DATELOGIC.SETTINGS_CONTEXT_US_ORDER` | `settings` (settings text, can be left out) | a number |
| `RICEMATH.DATELOGIC.SETTINGS_CONTEXT_ALL_HOURS` | `settings` (settings text, can be left out) | a number |
| `RICEMATH.DATELOGIC.SETTINGS_CONTEXT_NEAREST_PREFERS_LATER` | `settings` (settings text, can be left out) | a number |
| `RICEMATH.DATELOGIC.ZONE_EVENTS_SECONDS_OF` | `value` (an Excel date number) | a number |
| `RICEMATH.DATELOGIC.ZONE_EVENTS_FIELDS_FROM` | `seconds` (a number) | an Excel date number |
| `RICEMATH.DATELOGIC.TEXT_SESSION_SHOWN` | `value` (an Excel date number) | text |
<!-- functions:end -->

## Release notes

- 0.1.0: first version. It has the custom functions in the table above, the generated
  `functions.json` and `manifest.xml`, and a Node test run with 694 scenarios that give the same
  result as Rust.
