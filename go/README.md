# datelogic for Go

Pure Go port of the Rust crate `ricemath-datelogic`. Module
`github.com/ricemath/ricemath-datelogic/go`, package `datelogic`, standard library only.
Settings use functional options (`NewSettings(WithLanguage(...), WithNow(...))`). The present time
is an argument; without `WithNow` the system clock is used.

## Modules that are there

- `encoding`, `calendar`, `week`, `edge_calendar` and `error` (all functions).
- Finished functions of `compare` (`compare_fields`), `arithmetic` (`CalcMode::from_name`) and
  `settings` (the instant type, settings options, zone names and language tables).

## Modules that are open

`arithmetic` (rest), `business`, `business_arith`, `compare` (rest), `config`, `date_set`, `events`,
`format`, `interval`, `language`, `lifecycle`, `navigation`, `offset_text`, `one_call`, `parse`,
`parse_text`, `partial`, `pattern`, `recurrence`, `serialized`, `settings` (rest), `supplied`,
`text_session`, `value`, `working` and `zone_events`. The rows DATELOGIC-GO-PORT-R01 to R10 port them.
`openModules` in `coverage_test.go` has the same list.

## Reasons

- `week::WeekRules::new` — the Go constructor is `NewWeekRules`; Go names a constructor with the prefix New
- `language::WordTable::to_english` — needs the phrase lexicons of the 16 languages (about 1900 lines of Rust data and rules); the Go tables hold only names, so the lexicons are a separate row
- `language::WordTable::english` — Go gives it as `NewWordTable("english")`
