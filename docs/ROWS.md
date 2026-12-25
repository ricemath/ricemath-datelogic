# Build order

This is a proposed order for the implementation. There are 46 tasks. Together they cover all 5496
scenarios, each scenario one time.

Rules for each task:

- A task changes at most 30 files and 3000 lines. Generated data files are not in this count. If a
  task becomes larger, divide it.
- Do not change `spec/`. If a scenario looks wrong, report it (`docs/DIFFERENCES.md`, section 3).
- The command of the task must pass, and the commands of all finished tasks must continue to pass.
  `tools/gate.sh` must also pass.
- Add the public functions of the task to `src/`, with documentation and unit tests. The adapter
  only translates between JSON and the public functions.
- Small parts of a feature can use functions of a later task, for example one directive or one
  setting. Then implement the smallest part that the scenario needs.
- `tools/spec_enabled.sh DL-24` runs the scenarios of one task. When they pass, add the file
  `tools/spec-enabled/DL-24.txt` with one line, the task number. The gate then runs these scenarios
  each time. Tasks with 0 scenarios have no such file.
- Tasks without a dependency between them can run at the same time.

A command starts the adapter of this repository, because `BDD_ADAPTER` is not set. `spec/run.sh`
accepts all options of pytest. The option `--only` selects feature files.

| Task | Subject | Needs | Scenarios |
| --- | --- | --- | --- |
| DL-01 | Structure of the library and the adapter | - | 0 |
| DL-02 | Civil date core: leap years, lengths, day numbers, weekdays | DL-01 | 363 |
| DL-03 | Ordinals, checks and the Nth weekday | DL-02 | 136 |
| DL-04 | Week rules | DL-02 | 428 |
| DL-05 | Calendar arithmetic on field lists | DL-03, DL-04 | 135 |
| DL-06 | Settings store and context | DL-01 | 0 |
| DL-07 | Zone data | DL-01 | 0 |
| DL-08 | Zone periods | DL-05, DL-07 | 145 |
| DL-09 | Zone names | DL-06, DL-08 | 51 |
| DL-10 | Date value and ISO forms | DL-06, DL-08, DL-09 | 84 |
| DL-11 | English word tables, numeric and named dates | DL-10 | 110 |
| DL-12 | Times, zones, relative and composed text | DL-11 | 222 |
| DL-13 | Offsets in date text | DL-12 | 42 |
| DL-14 | Partial parsing | DL-12 | 203 |
| DL-15 | State after a parse | DL-14 | 97 |
| DL-16 | Change parts of a date | DL-12 | 155 |
| DL-17 | Render dates | DL-12, DL-04 | 76 |
| DL-18 | Parse with an explicit pattern | DL-17 | 154 |
| DL-19 | Durations: grammar and normalization | DL-11 | 209 |
| DL-20 | Render durations | DL-19, DL-17 | 44 |
| DL-21 | Compare dates and durations | DL-19, DL-12 | 61 |
| DL-22 | Add, subtract and difference | DL-20 | 145 |
| DL-23 | Calculation modes and limits | DL-22 | 113 |
| DL-24 | Move to a weekday or a time | DL-12 | 127 |
| DL-25 | Serialized values | DL-19, DL-13 | 213 |
| DL-26 | Frequency grammar | DL-23 | 136 |
| DL-27 | Retrieval and mixed ranges | DL-26 | 89 |
| DL-28 | Holiday definitions and lists | DL-27 | 28 |
| DL-29 | Recurrence modifiers | DL-28 | 147 |
| DL-30 | Recurrence arguments, life cycle and one-call functions | DL-29 | 102 |
| DL-31 | Conversions between zones | DL-09, DL-28 | 37 |
| DL-32 | Zone settings and discovery | DL-17 | 60 |
| DL-33 | Business days | DL-28 | 17 |
| DL-34 | Business arithmetic and daylight saving | DL-33, DL-23 | 106 |
| DL-35 | One-call arithmetic functions | DL-34 | 77 |
| DL-36 | Events | DL-33 | 20 |
| DL-37 | Settings through the public functions | DL-32, DL-33, DL-30 | 255 |
| DL-38 | Life cycle of values | DL-37 | 57 |
| DL-39 | Mixed scripts | DL-38, DL-34, DL-36, DL-15, DL-16, DL-18 | 178 |
| DL-40 | Language selection, encodings and English | DL-30, DL-12, DL-17 | 50 |
| DL-41 | Danish, Norwegian, Swedish | DL-40 | 156 |
| DL-42 | Dutch, German, Finnish | DL-40 | 156 |
| DL-43 | Catalan, French, Italian | DL-40 | 153 |
| DL-44 | Portuguese, Romanian, Spanish | DL-40 | 153 |
| DL-45 | Polish, Russian, Turkish | DL-40 | 156 |
| DL-46 | Language names and aliases | DL-41, DL-42, DL-43, DL-44, DL-45 | 50 |

## Foundation

Values, calendar functions, settings and zone data. Other tasks use these parts, so they come first.

### DL-01: Structure of the library and the adapter

- Needs: nothing
- Scenarios: 0
- Work: Make one module in `src/` for each area (value, calendar, settings, zone, parse, format, arithmetic, recurrence, business, language) and one adapter file in `src/bin/adapter/` for each family. Move `answer()` to a table from operation name to handler. Add the error type with the codes of section 1.6 of the protocol. The operations continue to answer `not-implemented`.
- Must pass:

  ```sh
  tools/gate.sh
  ```

### DL-02: Civil date core: leap years, lengths, day numbers, weekdays

- Needs: DL-01
- Scenarios: 363
- Features: `calendar-lengths/all-months-and-short-years`, `calendar-lengths/edge-lengths`, `calendar-lengths/month-lengths`, `calendar-lengths/unusual-arguments`, `calendar-lengths/year-lengths`, `epoch/epoch-edges`, `epoch/epoch`, `leap-years/gregorian-cycle`, `leap-years/invalid-and-outside`, `leap-years/short-years`, `weekdays/gregorian-boundaries`, `weekdays/invalid-and-short-years`, `weekdays/weekdays`
- Work: Leap years, days in a month and a year, weekday, day number, epoch seconds, and the setting for short years in these functions.
- Must pass:

  ```sh
  spec/run.sh test_calendar_lengths.py test_epoch.py test_leap_years.py test_weekdays.py
  ```

### DL-03: Ordinals, checks and the Nth weekday

- Needs: DL-02
- Scenarios: 136
- Features: `calendar-checks/date-validation`, `calendar-checks/edge-validation`, `calendar-checks/input-shapes`, `calendar-checks/time-validation`, `nth-weekdays/edge-occurrences`, `nth-weekdays/invalid-inputs`, `nth-weekdays/month-occurrences`, `nth-weekdays/no-match-boundaries`, `nth-weekdays/year-occurrences`, `year-day-conversions/edges`, `year-day-conversions/forward`, `year-day-conversions/inverse`, `year-day-conversions/unusual-inputs`
- Work: Day of the year in the two directions, date and time checks, Nth weekday of a month or a year.
- Must pass:

  ```sh
  spec/run.sh test_calendar_checks.py test_nth_weekdays.py test_year_day_conversions.py
  ```

### DL-04: Week rules

- Needs: DL-02
- Scenarios: 428
- Features: `week-count-edges/configuration-state`, `week-count-edges/endpoint-years`, `week-count-edges/unusual-years`, `week-counts/boundaries`, `week-counts/week-counts`, `week-rules-edges/calendar-requests`, `week-rules-edges/first-weekday-overrides`, `week-rules/week-rules`, `week-year-starts/configuration-state`, `week-year-starts/configured-starts`, `week-year-starts/endpoint-years`, `week-year-starts/unusual-years`
- Work: All week-one rules, first weekday, week number, number of weeks, first day of a week and of a week-year.
- Must pass:

  ```sh
  spec/run.sh test_week_count_edges.py test_week_counts.py test_week_rules.py test_week_rules_edges.py test_week_year_starts.py
  ```

### DL-05: Calendar arithmetic on field lists

- Needs: DL-03, DL-04
- Scenarios: 135
- Features: `calendar/calendar-edges`, `calendar/calendar-positions`, `calendar/calendar-settings`, `calendar/calendar-validation`, `calendar/calendar`
- Work: The remaining `calendar.call` functions: add and subtract days and clock fields, positions of weekdays, times of the day, normalization.
- Must pass:

  ```sh
  spec/run.sh test_calendar.py
  ```

### DL-06: Settings store and context

- Needs: DL-01
- Scenarios: 0
- Work: A context with all settings of section 1.5 of the protocol, their defaults, their checks, the fixed clock and the rules for copies. Put unit tests in the module. The scenarios of the settings are in DL-37, because they read the settings through parsed and rendered dates.
- Must pass:

  ```sh
  tools/gate.sh
  ```

### DL-07: Zone data

- Needs: DL-01
- Scenarios: 0
- Work: A tool in `tools/` that makes a compact data file from the IANA release 2026c in `data/tzdb-2026c/` (rules, links, abbreviations), and a reader for it. The data file is generated: record the release and its checksum, and do not edit it. Unit tests compare some zones with a small stored text that `zic` and `zdump` made from the same files.
- Must pass:

  ```sh
  tools/gate.sh
  ```

### DL-08: Zone periods

- Needs: DL-05, DL-07
- Scenarios: 145
- Features: `zone-periods/edges`, `zone-periods/fixed-zone-sign`, `zone-periods/period-for-date`, `zone-periods/period-lists`, `zone-transition-boundaries/edges`, `zone-transition-boundaries/instant-boundaries`, `zone-transition-boundaries/period-boundaries`
- Work: The period for a UTC instant and for a local time, lists of periods, transitions, missing and repeated hours, years after the last rule.
- Must pass:

  ```sh
  spec/run.sh test_zone_periods.py test_zone_transition_boundaries.py
  ```

### DL-09: Zone names

- Needs: DL-06, DL-08
- Scenarios: 51
- Features: `zone-names/abbreviations`, `zone-names/aliases`, `zone-names/offset-preferences`, `zone-names/resolution`, `zone-names/unusual-requests`
- Work: Names, links, aliases, abbreviations and offsets to a zone, and the preference lists.
- Must pass:

  ```sh
  spec/run.sh test_zone_names.py --only 'zone-names/abbreviations.feature' --only 'zone-names/aliases.feature' --only 'zone-names/offset-preferences.feature' --only 'zone-names/resolution.feature' --only 'zone-names/unusual-requests.feature'
  ```

## Parsing

English text to a date value. A date value has a civil date, a zone, an offset and an error.

### DL-10: Date value and ISO forms

- Needs: DL-06, DL-08, DL-09
- Scenarios: 84 (part of the files)
- Features: `parsing/date-text`
- Work: The date value and the ISO date forms, complete and truncated.
- Must pass:

  ```sh
  spec/run.sh test_parsing.py --only 'parsing/date-text.feature' -k "PARSE-ISO"
  ```

### DL-11: English word tables, numeric and named dates

- Needs: DL-10
- Scenarios: 110 (part of the files)
- Features: `parsing/date-text-truncated`, `parsing/date-text`
- Work: Month and weekday names, numeric forms with the date-order setting, month and year only, and the errors for bad text. Make the word table a data structure that other languages can fill later.
- Must pass:

  ```sh
  spec/run.sh test_parsing.py --only 'parsing/date-text.feature' --only 'parsing/date-text-truncated.feature' -k "not PARSE-ISO"
  ```

### DL-12: Times, zones, relative and composed text

- Needs: DL-11
- Scenarios: 222
- Features: `parsing/edges`, `replace-time/edge-cases`, `replace-time/replace-time`
- Work: Clock forms, zone suffixes, options that turn off groups of forms, short-year policy, holiday names, relative words, combined text, and the replacement of the time.
- Must pass:

  ```sh
  spec/run.sh test_parsing.py test_replace_time.py --only 'parsing/edges.feature' --only 'replace-time/*'
  ```

### DL-13: Offsets in date text

- Needs: DL-12
- Scenarios: 42
- Features: `fixed-offsets/edges`, `fixed-offsets/fixed-offsets`
- Work: Numeric offsets with and without a zone name.
- Must pass:

  ```sh
  spec/run.sh test_fixed_offsets.py
  ```

### DL-14: Partial parsing

- Needs: DL-12
- Scenarios: 203
- Features: `partial-parsing-edges/date-only-zones-and-gates`, `partial-parsing-edges/leading-token-shapes`, `partial-parsing-edges/more-edges`, `partial-parsing-edges/time-only-zones-and-fractions`, `partial-parsing/date-and-time-parts`, `partial-parsing/edges`, `partial-parsing/leading-tokens`
- Work: Date-only and time-only parsing, and a date at the start of a list of words. Some cases use simple rendering; add only the directives that they use.
- Must pass:

  ```sh
  spec/run.sh test_partial_parsing.py test_partial_parsing_edges.py
  ```

### DL-15: State after a parse

- Needs: DL-14
- Scenarios: 97
- Features: `completeness/edges`, `completeness/supplied-fields`, `input-history/edges`, `input-history/remembered-text`, `parse-cache/edges`, `parse-cache/full-parse-reset`, `parse-cache/partial-parse-reset`
- Work: The original text, the fields that the text supplied, and the readings after a second parse or after an error.
- Must pass:

  ```sh
  spec/run.sh test_completeness.py test_input_history.py test_parse_cache.py
  ```

### DL-16: Change parts of a date

- Needs: DL-12
- Scenarios: 155
- Features: `date-set/date-and-time`, `date-set/edge-cases`, `date-set/individual-fields`, `date-set/zone-and-zoned-date`
- Work: Set the date, the time, the zone or one field of a value.
- Must pass:

  ```sh
  spec/run.sh test_date_set.py
  ```

## Formatting

Dates to text, patterns to dates.

### DL-17: Render dates

- Needs: DL-12, DL-04
- Scenarios: 76
- Features: `rendering/basic-rendering`, `rendering/date-directive-edges`, `rendering/posix-rendering`, `rendering/repeated-rendering`, `rendering/text-rendering`, `rendering/week-numbering`, `rendering/zone-rendering`
- Work: All date directives, the two directive families, week directives and zone directives.
- Must pass:

  ```sh
  spec/run.sh test_rendering.py --only 'rendering/basic-rendering.feature' --only 'rendering/date-directive-edges.feature' --only 'rendering/posix-rendering.feature' --only 'rendering/repeated-rendering.feature' --only 'rendering/text-rendering.feature' --only 'rendering/week-numbering.feature' --only 'rendering/zone-rendering.feature'
  ```

### DL-18: Parse with an explicit pattern

- Needs: DL-17
- Scenarios: 154
- Features: `pattern-parsing/edges`, `pattern-parsing/explicit-patterns`
- Work: Patterns with directives and regular expressions. The two edge scenarios in a different language need its names; put those names in the word table.
- Must pass:

  ```sh
  spec/run.sh test_pattern_parsing.py
  ```

### DL-19: Durations: grammar and normalization

- Needs: DL-11
- Scenarios: 209
- Features: `arithmetic/delta-grammar-and-format-matrix`, `arithmetic/interval-changes`
- Work: The duration value (seven fields, a mode and a type), its text forms, changes, conversions and special patterns.
- Must pass:

  ```sh
  spec/run.sh test_arithmetic.py --only 'arithmetic/delta-grammar-and-format-matrix.feature' --only 'arithmetic/interval-changes.feature'
  ```

### DL-20: Render durations

- Needs: DL-19, DL-17
- Scenarios: 44
- Features: `rendering/duration-function-rendering`, `rendering/duration-rendering`
- Work: All duration directives.
- Must pass:

  ```sh
  spec/run.sh test_rendering.py --only 'rendering/duration-*'
  ```

## Arithmetic

Dates with durations.

### DL-21: Compare dates and durations

- Needs: DL-19, DL-12
- Scenarios: 61
- Features: `date-comparison/edge-cases`, `date-comparison/order`
- Work: Order of dates in different zones and of durations.
- Must pass:

  ```sh
  spec/run.sh test_date_comparison.py
  ```

### DL-22: Add, subtract and difference

- Needs: DL-20
- Scenarios: 145
- Features: `arithmetic/arithmetic-and-delta`
- Work: The first set of calculations, with the business-mode cases that need only the default work week.
- Must pass:

  ```sh
  spec/run.sh test_arithmetic.py --only 'arithmetic/arithmetic-and-delta.feature'
  ```

### DL-23: Calculation modes and limits

- Needs: DL-22
- Scenarios: 113
- Features: `arithmetic/arithmetic-calculation-modes`
- Work: Exact, semi-exact, approximate and business modes, inverse calculations, month ends, and the limits of the year range.
- Must pass:

  ```sh
  spec/run.sh test_arithmetic.py --only 'arithmetic/arithmetic-calculation-modes.feature'
  ```

### DL-24: Move to a weekday or a time

- Needs: DL-12
- Scenarios: 127
- Features: `navigation/text-edges`, `navigation/text-navigation`, `navigation/value-edges`, `navigation/value-navigation`
- Work: Previous and next weekday, week or time.
- Must pass:

  ```sh
  spec/run.sh test_navigation.py
  ```

### DL-25: Serialized values

- Needs: DL-19, DL-13
- Scenarios: 213
- Features: `value-serialization/edge-cases`, `value-serialization/join-fields`, `value-serialization/split-fields`, `value-serialization/unusual-requests`
- Work: Split and join of dates, offsets, times and durations in compact text, and readings in local time and UTC.
- Must pass:

  ```sh
  spec/run.sh test_value_serialization.py
  ```

## Recurrence

Events that repeat.

### DL-26: Frequency grammar

- Needs: DL-23
- Scenarios: 136
- Features: `recurrence/frequency-grammar`
- Work: The interval and the fixed fields of a frequency, the English phrases, ranges and the attempt limit.
- Must pass:

  ```sh
  spec/run.sh test_recurrence.py --only 'recurrence/frequency-grammar.feature'
  ```

### DL-27: Retrieval and mixed ranges

- Needs: DL-26
- Scenarios: 89
- Features: `recurrence/mixed-ranges`, `recurrence/retrieval`
- Work: The Nth event, next and previous event, and lists in a range.
- Must pass:

  ```sh
  spec/run.sh test_recurrence.py --only 'recurrence/retrieval.feature' --only 'recurrence/mixed-ranges.feature'
  ```

### DL-28: Holiday definitions and lists

- Needs: DL-27
- Scenarios: 28
- Features: `zones-business/holiday-definitions`, `zones-business/holiday-lists`
- Work: Holidays as dates, as dates without a year and as recurrences; the list of a year.
- Must pass:

  ```sh
  spec/run.sh test_zones_business.py --only 'zones-business/holiday-*'
  ```

### DL-29: Recurrence modifiers

- Needs: DL-28
- Scenarios: 147
- Features: `recurrence/modifiers`
- Work: All modifiers, with those that use business days and holidays.
- Must pass:

  ```sh
  spec/run.sh test_recurrence.py --only 'recurrence/modifiers.feature'
  ```

### DL-30: Recurrence arguments, life cycle and one-call functions

- Needs: DL-29
- Scenarios: 102
- Features: `recurrence/arguments-and-written-forms`, `recurrence/lifecycle`, `recurrence/one-call-functions`
- Work: Arguments, written forms, changes after a listing, and errors.
- Must pass:

  ```sh
  spec/run.sh test_recurrence.py --only 'recurrence/arguments-and-written-forms.feature' --only 'recurrence/lifecycle.feature' --only 'recurrence/one-call-functions.feature'
  ```

## Zones

Zone functions that use complete date values.

### DL-31: Conversions between zones

- Needs: DL-09, DL-28
- Scenarios: 37
- Features: `zones-business/conversions`, `zones-business/zones-business`
- Work: Conversions, zone changes and the mixed sessions of zones and holidays.
- Must pass:

  ```sh
  spec/run.sh test_zones_business.py --only 'zones-business/conversions.feature' --only 'zones-business/zones-business.feature'
  ```

### DL-32: Zone settings and discovery

- Needs: DL-17
- Scenarios: 60
- Features: `zone-names/date-settings`, `zone-names/discovery`
- Work: The settings that fix the clock and the zone, and the search methods for the local zone (environment, files, commands). The adapter supplies the environment that the scenario gives.
- Must pass:

  ```sh
  spec/run.sh test_zone_names.py --only 'zone-names/date-settings.feature' --only 'zone-names/discovery.feature'
  ```

## Business days

Work week, work hours, holidays and events.

### DL-33: Business days

- Needs: DL-28
- Scenarios: 17
- Features: `zones-business/business-days`
- Work: Is it a business day, next, previous and nearest business day.
- Must pass:

  ```sh
  spec/run.sh test_zones_business.py --only 'zones-business/business-days.feature'
  ```

### DL-34: Business arithmetic and daylight saving

- Needs: DL-33, DL-23
- Scenarios: 106
- Features: `arithmetic/arithmetic-dst-business-edges`
- Work: Business durations across weekends, holidays and daylight-saving changes.
- Must pass:

  ```sh
  spec/run.sh test_arithmetic.py --only 'arithmetic/arithmetic-dst-business-edges.feature'
  ```

### DL-35: One-call arithmetic functions

- Needs: DL-34
- Scenarios: 77
- Features: `arithmetic/one-call-functions`
- Work: Functions that have text arguments and text results.
- Must pass:

  ```sh
  spec/run.sh test_arithmetic.py --only 'arithmetic/one-call-functions.feature'
  ```

### DL-36: Events

- Needs: DL-33
- Scenarios: 20
- Features: `zones-business/events`
- Work: Named events at an instant, on a day or in an interval, and their total durations.
- Must pass:

  ```sh
  spec/run.sh test_zones_business.py --only 'zones-business/events.feature'
  ```

### DL-37: Settings through the public functions

- Needs: DL-32, DL-33, DL-30
- Scenarios: 255
- Features: `config-files/loading`, `config-files/sections`, `config-files/text-loading`, `configuration/configuration`, `configuration/context-kinds`, `configuration/settings`, `configuration/value-context`
- Work: All settings, configuration files with their sections, and the services of a context.
- Must pass:

  ```sh
  spec/run.sh test_config_files.py test_config_files_sections.py test_configuration.py
  ```

### DL-38: Life cycle of values

- Needs: DL-37
- Scenarios: 57
- Features: `value-lifecycle/calendar-and-zones`, `value-lifecycle/creation-and-context`, `value-lifecycle/kinds-and-metadata`, `value-lifecycle/value-state-and-errors`
- Work: Construction, copies, services, errors and settings of all value kinds.
- Must pass:

  ```sh
  spec/run.sh test_value_lifecycle.py
  ```

### DL-39: Mixed scripts

- Needs: DL-38, DL-34, DL-36, DL-15, DL-16, DL-18
- Scenarios: 178
- Features: `scripted-cases/date-arithmetic`, `scripted-cases/events`, `scripted-cases/one-call`, `scripted-cases/parsing-formats`, `scripted-cases/parsing-texts`, `scripted-cases/recurrence-failures`, `scripted-cases/recurrence-ranges`, `scripted-cases/values`, `scripted-cases/zone-rules`
- Work: No new functions. Find and correct the differences that remain.
- Must pass:

  ```sh
  spec/run.sh test_scripted_cases.py
  ```

## Languages

Each task adds data for a small number of languages. Use CLDR and other independent public word lists, and the words in the scenarios. The CLDR files are in `data/cldr-49.1.0/`. Record each other source in `docs/SOURCES.md`.

### DL-40: Language selection, encodings and English

- Needs: DL-30, DL-12, DL-17
- Scenarios: 50 (part of the files)
- Features: `day-ordinal/localized-day-ordinal`, `languages/every-language`, `languages/phrases`, `parsing/languages`, `rendering/language-rendering`
- Work: Selection of a language, the two encodings, the grammar data that a language needs, and English. The scenario for Hungarian shows a language that is not available: the names stay English.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py test_parsing.py test_rendering.py --only 'day-ordinal/localized-day-ordinal.feature' --only 'parsing/languages.feature' --only 'languages/every-language.feature' --only 'languages/phrases.feature' --only 'rendering/language-rendering.feature' -k "english or hungarian"
  ```

### DL-41: Danish, Norwegian, Swedish

- Needs: DL-40
- Scenarios: 156 (part of the files)
- Features: `day-ordinal/localized-day-ordinal`, `languages/every-language`, `languages/phrases`, `parsing/languages`, `rendering/language-rendering`
- Work: Words, ordinals, phrases and name forms of Danish, Norwegian, Swedish.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py test_parsing.py test_rendering.py --only 'day-ordinal/localized-day-ordinal.feature' --only 'parsing/languages.feature' --only 'languages/every-language.feature' --only 'languages/phrases.feature' --only 'rendering/language-rendering.feature' -k "danish or norwegian or swedish"
  ```

### DL-42: Dutch, German, Finnish

- Needs: DL-40
- Scenarios: 156 (part of the files)
- Features: `day-ordinal/localized-day-ordinal`, `languages/every-language`, `languages/phrases`, `parsing/languages`, `rendering/language-rendering`
- Work: Words, ordinals, phrases and name forms of Dutch, German, Finnish.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py test_parsing.py test_rendering.py --only 'day-ordinal/localized-day-ordinal.feature' --only 'parsing/languages.feature' --only 'languages/every-language.feature' --only 'languages/phrases.feature' --only 'rendering/language-rendering.feature' -k "dutch or german or finnish"
  ```

### DL-43: Catalan, French, Italian

- Needs: DL-40
- Scenarios: 153 (part of the files)
- Features: `day-ordinal/localized-day-ordinal`, `languages/every-language`, `languages/phrases`, `parsing/languages`, `rendering/language-rendering`
- Work: Words, ordinals, phrases and name forms of Catalan, French, Italian.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py test_parsing.py test_rendering.py --only 'day-ordinal/localized-day-ordinal.feature' --only 'parsing/languages.feature' --only 'languages/every-language.feature' --only 'languages/phrases.feature' --only 'rendering/language-rendering.feature' -k "catalan or french or italian"
  ```

### DL-44: Portuguese, Romanian, Spanish

- Needs: DL-40
- Scenarios: 153 (part of the files)
- Features: `day-ordinal/localized-day-ordinal`, `languages/every-language`, `languages/phrases`, `parsing/languages`, `rendering/language-rendering`
- Work: Words, ordinals, phrases and name forms of Portuguese, Romanian, Spanish.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py test_parsing.py test_rendering.py --only 'day-ordinal/localized-day-ordinal.feature' --only 'parsing/languages.feature' --only 'languages/every-language.feature' --only 'languages/phrases.feature' --only 'rendering/language-rendering.feature' -k "portuguese or romanian or spanish"
  ```

### DL-45: Polish, Russian, Turkish

- Needs: DL-40
- Scenarios: 156 (part of the files)
- Features: `day-ordinal/localized-day-ordinal`, `languages/every-language`, `languages/phrases`, `parsing/languages`, `rendering/language-rendering`
- Work: Words, ordinals, phrases and name forms of Polish, Russian, Turkish.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py test_parsing.py test_rendering.py --only 'day-ordinal/localized-day-ordinal.feature' --only 'parsing/languages.feature' --only 'languages/every-language.feature' --only 'languages/phrases.feature' --only 'rendering/language-rendering.feature' -k "polish or russian or turkish"
  ```

### DL-46: Language names and aliases

- Needs: DL-41, DL-42, DL-43, DL-44, DL-45
- Scenarios: 50
- Features: `day-ordinal/invalid-day`, `languages/selectors`
- Work: Ordinals of numbers that are not days, and all selector names and aliases of the languages.
- Must pass:

  ```sh
  spec/run.sh test_day_ordinal.py test_languages.py --only 'languages/selectors.feature' --only 'day-ordinal/invalid-day.feature'
  ```

## Edge cases and decided behaviour (version 0.2)

Tasks DL-47 to DL-69. DL-47 to DL-63 cover 9924 more scenarios. DL-64 to DL-69 change scenarios of
earlier tasks with the patch in `tools/spec-changes/` (decisions: `docs/DIFFERENCES.md`, section 4).

| Task | Subject | Needs | Scenarios |
| --- | --- | --- | --- |
| DL-47 | Text sessions and the format edge cases | DL-17, DL-18, DL-20, DL-30, DL-37, DL-66 | 461 |
| DL-48 | Edge cases of written dates | DL-47, DL-12, DL-13, DL-14, DL-64, DL-65 | 722 |
| DL-49 | Edge cases of times, zones and relative text | DL-48 | 630 |
| DL-50 | Edge cases of durations, patterns, repetitions and bad input | DL-49, DL-19, DL-20, DL-26 | 538 |
| DL-51 | Edge cases of settings and configuration files | DL-47, DL-33, DL-37, DL-65, DL-67 | 504 |
| DL-52 | Edge cases of English, encodings and language switching | DL-47, DL-40, DL-69 | 395 |
| DL-53 | Native wording of Danish, Norwegian, Swedish | DL-47, DL-41, DL-69 | 541 |
| DL-54 | Native wording of Dutch, German, Finnish | DL-47, DL-42, DL-69 | 522 |
| DL-55 | Native wording of Catalan, French, Italian | DL-47, DL-43, DL-69 | 536 |
| DL-56 | Native wording of Portuguese, Romanian, Spanish | DL-47, DL-44, DL-69 | 540 |
| DL-57 | Native wording of Polish, Russian, Turkish | DL-47, DL-45, DL-69 | 544 |
| DL-58 | Sessions over named values and the calendar edge cases | DL-05, DL-16, DL-24, DL-64 | 951 |
| DL-59 | Edge cases of zones and clock changes | DL-58, DL-31, DL-32 | 1055 |
| DL-60 | Edge cases of arithmetic | DL-58, DL-23, DL-34, DL-67 | 783 |
| DL-61 | Edge cases of working time, holidays and events | DL-58, DL-28, DL-33, DL-34, DL-36 | 653 |
| DL-62 | Edge cases of recurrences | DL-58, DL-29, DL-30, DL-67 | 489 |
| DL-63 | More reading, settings and recurrence cases | DL-39, DL-68 | 60 |
| DL-64 | Decided behaviour of calendar, weeks and leap years | DL-02, DL-03, DL-04 | changes |
| DL-65 | Decided behaviour of date text, values and settings | DL-12, DL-13, DL-16, DL-25, DL-37 | changes |
| DL-66 | Decided behaviour of rendering and patterns | DL-17, DL-18 | changes |
| DL-67 | Decided behaviour of calculation and recurrences | DL-23, DL-27 | changes |
| DL-68 | Decided behaviour in the mixed scripts | DL-39 | changes |
| DL-69 | Decided behaviour of language phrases | DL-41, DL-43, DL-45 | changes |

### DL-47: Text sessions and the format edge cases

- Needs: DL-17, DL-18, DL-20, DL-30, DL-37, DL-66
- Scenarios: 461
- Features: `edge-format/directives`, `edge-format/durations`, `edge-format/patterns`, `edge-format/posix`, `edge-format/week-fields`, `edge-format/zones`
- Work: Add the operation `text.session` (PROTOCOL.md section 4.16, all verbs) to the adapter, with public library functions behind each verb. Then make the format edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-47`

### DL-48: Edge cases of written dates

- Needs: DL-47, DL-12, DL-13, DL-14, DL-64, DL-65
- Scenarios: 722
- Features: `edge-parsing/iso-dates`, `edge-parsing/written-dates`, `edge-parsing/numeric-order`
- Work: Make the ISO, written and numeric date edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-48`

### DL-49: Edge cases of times, zones and relative text

- Needs: DL-48
- Scenarios: 630
- Features: `edge-parsing/relative`, `edge-parsing/times`, `edge-parsing/zones`
- Work: Make the relative, time and zone edge cases of date text pass.
- Must pass: `tools/spec_enabled.sh DL-49`

### DL-50: Edge cases of durations, patterns, repetitions and bad input

- Needs: DL-49, DL-19, DL-20, DL-26
- Scenarios: 538
- Features: `edge-parsing/durations`, `edge-parsing/patterns`, `edge-parsing/repetitions`, `edge-parsing/options`, `edge-parsing/recovery`, `edge-parsing/malformed`
- Work: Make the other parsing edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-50`

### DL-51: Edge cases of settings and configuration files

- Needs: DL-47, DL-33, DL-37, DL-65, DL-67
- Scenarios: 504
- Features: `edge-config/changes`, `edge-config/effects`, `edge-config/files`, `edge-config/interactions`, `edge-config/values`, `edge-config/working-time`
- Work: Make the settings edge cases pass. A changed setting or definition takes effect on the next use.
- Must pass: `tools/spec_enabled.sh DL-51`

### DL-52: Edge cases of English, encodings and language switching

- Needs: DL-47, DL-40, DL-69
- Scenarios: 395
- Features: `edge-language/english`, `edge-language/encodings`, `edge-language/switching`
- Work: Make these language edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-52`

### DL-53: Native wording of Danish, Norwegian, Swedish

- Needs: DL-47, DL-41, DL-69
- Scenarios: 541
- Features: `edge-language/danish`, `edge-language/norwegian`, `edge-language/swedish`
- Work: Make the native wording cases of these languages pass. They include wording that the language tables do not read yet: the rule for it is in `docs/DIFFERENCES.md`, section 4. Words come only from `data/cldr-49.1.0/` and the text of the scenarios.
- Must pass: `tools/spec_enabled.sh DL-53`

### DL-54: Native wording of Dutch, German, Finnish

- Needs: DL-47, DL-42, DL-69
- Scenarios: 522
- Features: `edge-language/dutch`, `edge-language/german`, `edge-language/finnish`
- Work: Make the native wording cases of these languages pass. They include wording that the language tables do not read yet: the rule for it is in `docs/DIFFERENCES.md`, section 4. Words come only from `data/cldr-49.1.0/` and the text of the scenarios.
- Must pass: `tools/spec_enabled.sh DL-54`

### DL-55: Native wording of Catalan, French, Italian

- Needs: DL-47, DL-43, DL-69
- Scenarios: 536
- Features: `edge-language/catalan`, `edge-language/french`, `edge-language/italian`
- Work: Make the native wording cases of these languages pass. They include wording that the language tables do not read yet: the rule for it is in `docs/DIFFERENCES.md`, section 4. Words come only from `data/cldr-49.1.0/` and the text of the scenarios.
- Must pass: `tools/spec_enabled.sh DL-55`

### DL-56: Native wording of Portuguese, Romanian, Spanish

- Needs: DL-47, DL-44, DL-69
- Scenarios: 540
- Features: `edge-language/portuguese`, `edge-language/romanian`, `edge-language/spanish`
- Work: Make the native wording cases of these languages pass. They include wording that the language tables do not read yet: the rule for it is in `docs/DIFFERENCES.md`, section 4. Words come only from `data/cldr-49.1.0/` and the text of the scenarios.
- Must pass: `tools/spec_enabled.sh DL-56`

### DL-57: Native wording of Polish, Russian, Turkish

- Needs: DL-47, DL-45, DL-69
- Scenarios: 544
- Features: `edge-language/polish`, `edge-language/russian`, `edge-language/turkish`
- Work: Make the native wording cases of these languages pass. They include wording that the language tables do not read yet: the rule for it is in `docs/DIFFERENCES.md`, section 4. Words come only from `data/cldr-49.1.0/` and the text of the scenarios.
- Must pass: `tools/spec_enabled.sh DL-57`

### DL-58: Sessions over named values and the calendar edge cases

- Needs: DL-05, DL-16, DL-24, DL-64
- Scenarios: 951
- Features: `edge-calendar/field-updates`, `edge-calendar/month-ends`, `edge-calendar/numbered-weekdays`, `edge-calendar/positions`, `edge-calendar/seeking`, `edge-calendar/weeks-at-year-ends`
- Work: Add the operation `edge.session` (PROTOCOL.md section 4.17) to the adapter, with public library functions behind each action. An action of a later task can stay `not-implemented` if no scenario of this task uses it. Then make the calendar edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-58`

### DL-59: Edge cases of zones and clock changes

- Needs: DL-58, DL-31, DL-32
- Scenarios: 1055
- Features: `edge-zones/epoch-seconds`, `edge-zones/skipped-and-repeated-clocks`, `edge-zones/transition-instants`, `edge-zones/zone-changes-of-dates`, `edge-zones/zone-names-and-lists`
- Work: Make the zone edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-59`

### DL-60: Edge cases of arithmetic

- Needs: DL-58, DL-23, DL-34, DL-67
- Scenarios: 783
- Features: `edge-arithmetic/interval-values`, `edge-arithmetic/month-and-year-steps`, `edge-arithmetic/steps-over-clock-changes`
- Work: Make the arithmetic edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-60`

### DL-61: Edge cases of working time, holidays and events

- Needs: DL-58, DL-28, DL-33, DL-34, DL-36
- Scenarios: 653
- Features: `edge-business/events`, `edge-business/holiday-rules`, `edge-business/workday-steps`, `edge-business/working-time-differences`, `edge-business/working-time-sums`
- Work: Make the business edge cases pass.
- Must pass: `tools/spec_enabled.sh DL-61`

### DL-62: Edge cases of recurrences

- Needs: DL-58, DL-29, DL-30, DL-67
- Scenarios: 489
- Features: `edge-recurrence/adjustments-and-bounds`, `edge-recurrence/calendar-selections`, `edge-recurrence/clock-changes`, `edge-recurrence/positions-and-cursor`, `edge-recurrence/rules-limits-and-changes`
- Work: Make the recurrence edge cases pass. A rule that can give no date is refused in a short time.
- Must pass: `tools/spec_enabled.sh DL-62`

### DL-63: More reading, settings and recurrence cases

- Needs: DL-39, DL-68
- Scenarios: 60
- Features: `reading-more/durations`, `reading-more/parsing`, `reading-more/range-ends`, `reading-more/recurrence`
- Work: Make the family `reading-more` pass. It uses the operation `script.run` of the scripted cases under a second family name.
- Must pass: `tools/spec_enabled.sh DL-63`

### DL-64: Decided behaviour of calendar, weeks and leap years

- Needs: DL-02, DL-03, DL-04
- Work: Apply `tools/spec-changes/DL-64.patch`, then change the code to agree.
- Must pass: `tools/spec_enabled.sh DL-02 DL-03 DL-04`

### DL-65: Decided behaviour of date text, values and settings

- Needs: DL-12, DL-13, DL-16, DL-25, DL-37
- Work: Apply `tools/spec-changes/DL-65.patch`, then change the code to agree.
- Must pass: `tools/spec_enabled.sh DL-12 DL-13 DL-16 DL-25 DL-37`

### DL-66: Decided behaviour of rendering and patterns

- Needs: DL-17, DL-18
- Work: Apply `tools/spec-changes/DL-66.patch`, then change the code to agree.
- Must pass: `tools/spec_enabled.sh DL-17 DL-18`

### DL-67: Decided behaviour of calculation and recurrences

- Needs: DL-23, DL-27
- Work: Apply `tools/spec-changes/DL-67.patch`, then change the code to agree.
- Must pass: `tools/spec_enabled.sh DL-23 DL-27`

### DL-68: Decided behaviour in the mixed scripts

- Needs: DL-39
- Work: Apply `tools/spec-changes/DL-68.patch`, then change the code to agree.
- Must pass: `tools/spec_enabled.sh DL-39`

### DL-69: Decided behaviour of language phrases

- Needs: DL-41, DL-43, DL-45
- Work: Apply `tools/spec-changes/DL-69.patch`, then change the code to agree.
- Must pass: `tools/spec_enabled.sh DL-41 DL-43 DL-45`
