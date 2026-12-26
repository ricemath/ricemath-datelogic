# ricemath_datelogic (Ada)

Ada 2022 port of the Rust crate. Each function gives a `Result` record (status, argument, reason) and raises no exception.
The present time is an argument; when it is left out the system clock is used.

## Ported modules

- module `calendar`: all 15 functions, in `src/ricemath_datelogic-calendar.ads`.
- module `week`: all 11 entries of the surface page, in `src/ricemath_datelogic-week.ads` (`Parse_Rule` is `WeekOneRule::parse`, `Make_Rules` is `WeekRules::new`). The scenarios of `week-year-starts` and `week-counts` are replayed.

## Tests

- The AUnit suite replays at least 300 table rows of `spec/features/` (week-year-starts, week-counts, calendar, calendar-checks, calendar-lengths, epoch, leap-years, nth-weekdays, weekdays, year-day-conversions), read in place. Each result equals the expected result that the Rust crate meets.
- The coverage test reads `docs/language-surface.md`: a `calendar` function must be in the package; a function of another module needs its module named below with a reason.

## Open modules (continuation task)

Each module below is not ported in this task part. The reason is the dependency: it needs the Ada types for Context, WordTable, Schedule, Interval, Env, zone data or a parsed value, and these types do not exist in the crate yet. The next task builds them, then ports the modules in the order of the list.

- module `arithmetic`: `from_name`, `check_size`, `range_interrupts` and `add_fields` are in `src/ricemath_datelogic-arithmetic.ads`. The other functions (`add_interval`, `add_business`, `difference`, `invert_interval`, `invert_business`, `civil`) are open: they need Interval, Schedule and text parsing types that do not exist in the crate yet
- module `business`: open, needs the shared Ada types of the list above
- module `business_arith`: open, needs the shared Ada types of the list above
- module `compare`: open, needs the shared Ada types of the list above
- module `config`: open, needs the shared Ada types of the list above
- module `date_set`: open, needs the shared Ada types of the list above
- module `edge_calendar`: open, needs the shared Ada types of the list above
- module `encoding`: open, needs the shared Ada types of the list above
- module `error`: open, needs the shared Ada types of the list above
- module `events`: open, needs the shared Ada types of the list above
- module `format`: open, needs the shared Ada types of the list above
- module `interval`: open, needs the shared Ada types of the list above
- module `language`: open, needs the shared Ada types of the list above
- module `lifecycle`: open, needs the shared Ada types of the list above
- module `navigation`: open, needs the shared Ada types of the list above
- module `offset_text`: open, needs the shared Ada types of the list above
- module `one_call`: open, needs the shared Ada types of the list above
- module `parse`: open, needs the shared Ada types of the list above
- module `parse_text`: open, needs the shared Ada types of the list above
- module `partial`: open, needs the shared Ada types of the list above
- module `pattern`: open, needs the shared Ada types of the list above
- module `recurrence`: open, needs the shared Ada types of the list above
- module `serialized`: open, needs the shared Ada types of the list above
- module `settings`: open, needs the shared Ada types of the list above
- module `supplied`: open, needs the shared Ada types of the list above
- module `text_session`: open, needs the shared Ada types of the list above
- module `value`: open, needs the shared Ada types of the list above
- module `working`: open, needs the shared Ada types of the list above
- module `zone_events`: open, needs the shared Ada types of the list above
