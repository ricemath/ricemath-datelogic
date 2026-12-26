# datelogic for Go

Pure Go port of the Rust crate `ricemath-datelogic`. Module
`github.com/ricemath/ricemath-datelogic/go`, package `datelogic`, standard library only.
Settings use functional options (`NewSettings(WithLanguage(...), WithNow(...))`). The present time
is an argument; without `WithNow` the system clock is used.

## Ported modules

- `encoding` (all functions), `compare::compare_fields`, `calendar` (all functions), `week` and `edge_calendar` (all functions), `compare::compare_fields`, `error::Error::from_code`, the instant type, settings, zone names and language tables.

## Not ported

The rest of the functions of `docs/language-surface.md` are not ported in this change. They have no
reason that allows leaving them out, so `TestLanguageSurfaceCoverage` fails and lists their count
until each module is ported or a line of the form "- `rust::path` — reason" is added here.
Open modules (encoding done): arithmetic (only `CalcMode::from_name` is done), business, business_arith, compare, date_set, and the modules that follow
them in the page.

- `week::WeekRules::new` — the Go constructor is `NewWeekRules`; Go names a constructor with the prefix New
