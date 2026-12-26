# datelogic for Go

Pure Go port of the Rust crate `ricemath-datelogic`. Module
`github.com/ricemath/ricemath-datelogic/go`, package `datelogic`, standard library only.
Settings use functional options (`NewSettings(WithLanguage(...), WithNow(...))`). The present time
is an argument; without `WithNow` the system clock is used.

## Modules that are there

- `encoding`, `calendar`, `week`, `edge_calendar` and `error` (all functions).
- `language`, `offset_text`, `relative_span` and `supplied`: `WordTable` (`NewWordTable`, `MonthOf`, `WeekdayOf`, `Ordinal`), `DateTextFlags`, `TimeTextFlags`; the rest has a reason below.
- Finished functions of `compare` (`compare_fields`), `arithmetic` (`CalcMode::from_name`) and
  `settings` (all functions: the instant type, settings options, zone names, language tables and `Context`).
- `config` (all functions). The period of a local time in a clock setting comes from the zone data of the Go standard library (`time/tzdata`), not from the IANA files of `data/`.

## Modules that are open

`arithmetic` (rest), `business`, `business_arith`, `compare` (rest), `date_set`, `events`,
`format`, `interval`, `lifecycle`, `navigation`, `one_call`, `parse`,
`parse_text`, `partial`, `pattern`, `recurrence`, `serialized`,
`text_session`, `value`, `working` and `zone_events`. The rows DATELOGIC-GO-PORT-R01 to R10 port them.
`openModules` in `coverage_test.go` has the same list.

## Reasons

- `settings::Context::new` — the Go constructor is `NewContext`; Go names a constructor with the prefix New
- `settings::Context::fixed` — the Go constructor is `NewFixedContext`; Go names a constructor with the prefix New
- `config::Config::new` — the Go constructor is `NewConfig`; Go names a constructor with the prefix New
- `config::Config::context_mut` — Go gives it as `Config.Context`, which returns the pointer that the configuration owns, so it can change the context
- `week::WeekRules::new` — the Go constructor is `NewWeekRules`; Go names a constructor with the prefix New
- `language::WordTable::to_english` — needs the phrase lexicons of the 16 languages (about 1900 lines of Rust data and rules); the Go tables hold only names, so the lexicons are a separate row
- `language::WordTable::english` — Go gives it as `NewWordTable("english")`
- `language::OrdinalStyle::text` — the ordinal style is inside the language table in Go; `WordTable.Ordinal` writes the text
- `language::WordTable::selected` — Go gives it as `NewWordTable`, which fails for an unknown language instead of keeping English
- `language::WordTable::for_language` — Go gives it as `NewWordTable`
- `language::WordTable::french` — a table is chosen by name with `NewWordTable("french")`; there is no constructor for each language
- `language::WordTable::relative_day` — a phrase-rewrite helper of `to_english`; it needs the per-language phrase lexicons, which the Go tables do not hold, so it goes with `to_english` in a later row
- `language::WordTable::phrases_to_english` — a phrase-rewrite helper of `to_english`; it needs the per-language phrase lexicons, which the Go tables do not hold, so it goes with `to_english` in a later row
- `language::WordTable::english_names` — a phrase-rewrite helper of `to_english`; it needs the per-language phrase lexicons, which the Go tables do not hold, so it goes with `to_english` in a later row
- `language::WordTable::words_to_english` — a phrase-rewrite helper of `to_english`; it needs the per-language phrase lexicons, which the Go tables do not hold, so it goes with `to_english` in a later row
- `language::WordTable::to_english_phrase` — a phrase-rewrite helper of `to_english`; it needs the per-language phrase lexicons, which the Go tables do not hold, so it goes with `to_english` in a later row
- `offset_text::OffsetParsed::offset_text` — takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the zone offset text is a part of the date_set and zone functions
- `offset_text::OffsetParsed::formatted` — returns inner Rust values of `OffsetParsed`; the text of a zone offset is a part of the date_set and zone functions
- `offset_text::parse_offset_datetime` — takes `ZoneNames` and returns `OffsetParsed`, inner Rust values; it needs the zone-aware parser of the parse rows
- `supplied::parse_pattern` — takes the Rust `Options` and the `Parsed` result; it needs the parse types of the parse rows
