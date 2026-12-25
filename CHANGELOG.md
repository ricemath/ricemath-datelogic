# Changelog

All notable changes to `ricemath-datelogic` are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/). Until 1.0, a change of the minor number may change the
API.

## [0.1.0] - unreleased

### Added

- The executable specification (`spec/`): 5496 scenarios and the adapter protocol.
- The zone data (IANA release 2026c) and the language data (Unicode CLDR 49.1.0) in `data/`.
- The structure of the crate and an adapter that answers `not-implemented` to each operation.
- DL-39 (in progress): the actions of the mixed scripts for dates, durations, recurrences, zones, events and the one-call functions (`ValueItem::parse_pattern`, `occurrences`, `occurrence`, `occurrence_step`, `set_date_value`, `civil`, `read_civil`, `store_error_code`). 123 of 178 scenarios of the family pass; `tools/spec-enabled/DL-39.txt` is not added yet.
