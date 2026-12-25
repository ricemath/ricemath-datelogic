# Changelog

All notable changes to `ricemath-datelogic` are written here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate follows
[Semantic Versioning](https://semver.org/). Until 1.0, a change of the minor number may change the
API.

## [0.1.0] - unreleased

### Changed

- Language phrases: `avui` is the start of the day, `sidste mandag`, `siste mandag` and `lundi dernier` are the weekday before today, and Russian `3 дня позже` keeps the time of day.

### Added

- The executable specification (`spec/`): 5496 scenarios and the adapter protocol.
- The zone data (IANA release 2026c) and the language data (Unicode CLDR 49.1.0) in `data/`.
- The structure of the crate and an adapter that answers `not-implemented` to each operation.
