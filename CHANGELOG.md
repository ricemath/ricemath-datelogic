# Changelog

All notable changes to `ricemath-datelogic` are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/). Until 1.0, a change of the minor number may change the
API.

## DL-53

- Danish, Norwegian and Swedish: native phrase wording of relative days, times of day, lengths of
  time and repetitions; the letters `å` and `ø` read like `a` and `o` when the accent is left out.

## DL-54

- Dutch and Finnish: native phrase wording of relative days, times of day, lengths of time and
  repetitions.

## [0.1.0] - unreleased

### Added

- Excel (Office.js) package `excel/` with custom functions in the namespace `RICEMATH.DATELOGIC` over the JavaScript package, generated `functions.json` and manifest, scenario replay, a coverage test, and user page `excel/README.md`.
- JavaScript and TypeScript package `@ricemath/datelogic` (`wasm/`, WebAssembly over the C library): all functions of the C library, `Date` and ISO conversion, user page `wasm/js/README.md`, and Node tests that replay scenarios of `spec/features/`, check the coverage of `docs/language-surface.md` and run the example of the page.

### Changed

- Edge cases of patterns, repetitions and bad input (DL-50): month, day and clock fields need two digits; a pattern with no field is refused; an ordinal ending must fit its day; a week that the year lacks is refused; `%s` cuts a fraction; the value of a pattern read shows the wall time of the zone in the text; a signed count of seconds is read from the clock; counted weekdays accept `every` and `each`; a very long run of blanks or very many words is refused; with no kept value a date reads at midnight.
- Recurrence limits (DL-62): a rule that is refused shows at once in a session; a list of positions keeps a position that is written twice; a range of weeks counts from both ends of the month; the number of attempts limits a search for the next event; a mixed range of days refuses a period with a skipped local time.
- Written and ISO date edge cases: `2040w093` and `W09` are read, a week form without a year can pass the end of the year, `52nd Friday in 2041` and `last Monday March 2041` are read, `Sunday week 22` and `Sunday 22nd week in 2041` are read, a weekday name alone is the last such day, a weekday beside an ISO date and clock or in parentheses is refused, and a multibyte dash no longer panics.
- Zones (DL-59): a rule change on the first instant of a zone line counts as made; zone names rank zones that use an offset or label today first, and `std` or `dst` only orders; an offset with a label that contradicts it is rejected; two readings of a repeated hour compare equal on the clock of the first zone.
- Mixed scripts: `next week Sunday` gives a date, `-9-W02-3` is rejected, and `following` and `preceding` after an empty listing and a second listing after new modifiers give correct results.
- Language phrases: `avui` is the start of the day, `sidste mandag`, `siste mandag` and `lundi dernier` are the weekday before today, and Russian `3 дня позже` keeps the time of day.

### Added

- DL-61: edge cases of working time, holidays and events (653 scenarios). Working time counts in the work week and hours of the settings, a zero amount stays at the end of a work day, a week of a semi difference is a work week, an event length can be `H:M:S` or `+H:M:S`, names of one state are sorted, and the end of a span can be a state change. `tools/spec-enabled/DL-61.txt` is added.
- C library `ricemath-datelogic-capi` (`capi/`): header `capi/include/ricemath_datelogic.h`, user page `docs/c-api.md`, a C example program that the gate compiles with `-Wall -Wextra -Werror` and runs, and a test that compares at least 300 scenarios of `spec/features/` through C and through Rust.

- Text sessions (`text_session`): read, write, duration and setting verbs over one configuration, and the format edge cases of zones, selectors and a lone `Z` zone.

- The executable specification (`spec/`): 5496 scenarios and the adapter protocol.
- The zone data (IANA release 2026c) and the language data (Unicode CLDR 49.1.0) in `data/`.
- The structure of the crate and an adapter that answers `not-implemented` to each operation.
- DL-39: the actions of the mixed scripts for dates, durations, recurrences, zones, events and the one-call functions (`ValueItem::parse_pattern`, `occurrences`, `occurrence`, `occurrence_step`, `set_date_value`, `civil`, `read_civil`, `store_error_code`). 177 of 178 scenarios pass; SCR-ARI-007 is undecided. `tools/spec-enabled/DL-39.txt` is added.
- The 16 languages: Catalan, Danish, Dutch, English, Finnish, French, German, Italian, Norwegian,
  Polish, Portuguese, Romanian, Russian, Spanish, Swedish and Turkish. Each has month and weekday
  names, and is selected by its English name, its own name or a code such as `de` or `de_de`.
- Ordinal text for a number that is not a day: a fraction is cut, 32 and above give no text, and a
  number below 1 is an error.
- Calculation: an uppercase mode name is rejected. Recurrence: a negative index of an interval recurrence clamps a missing day instead of answering absent (DL-67).

### Changed

- Rendering: `%%0` keeps the zero; POSIX `%W` and `%U` show the week count of the calendar year
  (week 00 before the first week, 53 stays 53); `%L` and `%U` use the Sunday-first week rule.
- Patterns: a Sunday week with a weekday gives that day; text after epoch seconds is refused with
  `pattern/unrecognized`.

## Unreleased

- DL-63: reading cases; a known abbreviation with a wrong offset is `parse/invalid-in-zone`.

- C library, part 1: `capi/` crate with the shared base and the functions that need no handle,
  `docs/language-surface.md` and its check tool.
- DL-58: `edge.session` adapter operation for the family `edge-calendar`; library module
  `edge_calendar`; a strict weekday seek never keeps the present day.

- DL-52: bytes are read under named encodings and under the encodings a language tries by itself; a bare weekday is that day in the current week; text sessions list repetitions and give the duration mode; fixed a panic on a 16-byte chunk with multi-byte letters.
