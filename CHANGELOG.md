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

### Changed

- Rendering: `%%0` keeps the zero; POSIX `%W` and `%U` show the week count of the calendar year
  (week 00 before the first week, 53 stays 53); `%L` and `%U` use the Sunday-first week rule.
- Patterns: a Sunday week with a weekday gives that day; text after epoch seconds is refused with
  `pattern/unrecognized`.
