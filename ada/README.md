# ricemath_datelogic (Ada)

Ada 2022 port of the Rust crate. Each function gives a `Result` record (status, argument, reason) and raises no exception.
The present time is an argument; when it is left out the system clock is used.

## Ported modules

- module `calendar`: all 15 functions, in `src/ricemath_datelogic-calendar.ads`.
- module `week`: all 11 entries of the surface page, in `src/ricemath_datelogic-week.ads` (`Parse_Rule` is `WeekOneRule::parse`, `Make_Rules` is `WeekRules::new`). The scenarios of `week-year-starts` and `week-counts` are replayed.

## Tests

- The AUnit suite replays at least 300 table rows of `spec/features/` (week-year-starts, week-counts, calendar, calendar-checks, calendar-lengths, epoch, leap-years, nth-weekdays, weekdays, year-day-conversions), read in place. Each result equals the expected result that the Rust crate meets.
- The coverage test reads `docs/language-surface.md`. It has one list of the open modules. A function of a module in the list is not an error. A function of each other module needs an Ada function or a reason in this file. The test fails when a module of the list is already complete.

## Open modules

Each module below needs Ada types (Context, WordTable, Schedule, Interval, Env, zone data, parsed value) that the crate does not have yet.

- module `arithmetic` (partly): `from_name`, `check_size`, `range_interrupts` and `add_fields` are in `src/ricemath_datelogic-arithmetic.ads`. `add_interval`, `add_business`, `difference`, `invert_interval`, `invert_business` and `civil` need Interval and Schedule types.
- module `business`: open, needs the Ada types named above
- module `business_arith`: open, needs the Ada types named above
- module `compare`: open, needs the Ada types named above
- module `config`: open, needs the Ada types named above
- module `date_set`: open, needs the Ada types named above
- module `edge_calendar`: open, needs the Ada types named above
- module `encoding`: open, needs the Ada types named above
- module `error`: open, needs the Ada types named above
- module `events`: open, needs the Ada types named above
- module `format`: open, needs the Ada types named above
- module `interval`: open, needs the Ada types named above
- module `language`: open, needs the Ada types named above
- module `lifecycle`: open, needs the Ada types named above
- module `navigation`: open, needs the Ada types named above
- module `offset_text`: open, needs the Ada types named above
- module `one_call`: open, needs the Ada types named above
- module `parse`: open, needs the Ada types named above
- module `parse_text`: open, needs the Ada types named above
- module `partial`: open, needs the Ada types named above
- module `pattern`: open, needs the Ada types named above
- module `recurrence`: open, needs the Ada types named above
- module `serialized`: open, needs the Ada types named above
- module `settings`: open, needs the Ada types named above
- module `supplied`: open, needs the Ada types named above
- module `text_session`: open, needs the Ada types named above
- module `value`: open, needs the Ada types named above
- module `working`: open, needs the Ada types named above
- module `zone_events`: open, needs the Ada types named above
