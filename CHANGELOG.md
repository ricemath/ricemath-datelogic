# Changelog

All notable changes to `ricemath-datelogic` are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/). Until 1.0, a change of the minor number may change the
API.

## [0.1.0] - unreleased

### Changed

- Zones (DL-59): a rule change on the first instant of a zone line counts as made; zone names rank zones that use an offset or label today first, and `std` or `dst` only orders; an offset with a label that contradicts it is rejected; two readings of a repeated hour compare equal on the clock of the first zone.
- Mixed scripts: `next week Sunday` gives a date, `-9-W02-3` is rejected, and `following` and `preceding` after an empty listing and a second listing after new modifiers give correct results.
- Language phrases: `avui` is the start of the day, `sidste mandag`, `siste mandag` and `lundi dernier` are the weekday before today, and Russian `3 дня позже` keeps the time of day.

### Added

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

- C library, part 1: `capi/` crate with the shared base and the functions that need no handle,
  `docs/language-surface.md` and its check tool.
- DL-58: `edge.session` adapter operation for the family `edge-calendar`; library module
  `edge_calendar`; a strict weekday seek never keeps the present day.
