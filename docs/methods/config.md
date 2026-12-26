# Methods: config

Source: `src/config.rs`. A `Config` wraps a `Context` and keeps the texts that the interfaces show back
(language, encoding, order, search limit, range, all-hours flag), the names set explicitly, and a flag for
the zone service. Keys are trimmed and lower-cased.

## read_from_disk

Calculates: the text of a file of the working folder. Steps: a path that is not a file is
`FileError::Missing`; a read error is `FileError::Unreadable`; else the text.

## config-new

Builds a configuration over a context. The stored texts are taken from the context values of
`numericdateorder`, `language`, `encoding`, `repeatsearchlimit`, `repeatrange` (empty when missing);
the zone service is on. No error.

## config-set_zone_service

Sets the flag. Without a zone service the settings `fixedclock`, `runningclock` and `tz` give the
diagnostic `needs-zone-service` and change nothing.

## config-names

Returns the sorted names of all settings, without `encoding` and `settingsfile`. No error.

## config-context

Returns a shared reference to the context. No error.

## config-context_mut

Returns a mutable reference to the context. No error.

## config-set

Calculates: one setting applied by name; diagnostics go to the report; a setting that is not accepted
changes nothing. Steps: `needs-zone-service` check; then a `match` on the key. `restoredefaults` rebuilds
the configuration but keeps the clock and the zone flag. `settingsfile` reads a file through the reader
(depth at most 16: `missing-file`; `unreadable-file`) and loads it. `language` needs a language that has a
word table (`invalid-language`). `encoding` takes at most two known names. `serializedform` takes 0, 1 or
2 (`invalid-value`). `repeatrange` stores a lower-case form; a text with another case gives the context
`none`. `januaryfirstrule` and `tz` give `deprecated-setting`. `fixedclock`/`runningclock` check the zone
and the wall time with the zone data (`invalid-zone`); `fixedclock now` uses the system clock. The business
week needs start < end; the business day needs start < end in seconds; all-hours 1 sets 00:00 to 24:00.
Other names go to the context: unknown name `unknown-setting`; other error `invalid-setting`.
Gap: the diagnostics are set by the scenarios (`spec/PROTOCOL.md`); there is no published source.

## config-load_text

Calculates: the effect of the text of a configuration file. Steps: lines are trimmed; empty lines and
lines that start with `#` are skipped; `*name` starts a section (`conf`, `holidays`, `events`; else
diagnostic `unknown-section` and the section is skipped); a line without `=` stops the load and sets
`invalid_line`; in `Conf` the line is a `set`, in `Holidays` and `Events` it adds an entry to the context.
Gap: the file form is set by the scenarios.

## config-search_limit

Calculates: the attempt limit. Equation: the stored text parsed as `i64`, 100 when it is not a number.

## config-get_text

Calculates: a setting as text. Steps: a raw text remembered by `set` wins; else the stored text for the
names that have one; flags `fixedclock` and `runningclock` are `0` or `1` (running implies fixed); names
that only act give an empty text; every other name comes from the context. Error: `SetUnknownOption`.

## config-get_typed

Calculates: a setting as a typed value. Steps: the clock flags are numbers; `firstweekday`,
`businessweekstart`, `businessweekend` (when not set explicitly) and `businessdayallhours` (when no text
was stored) are numbers parsed from the text (0 when not a number); all others are `Value::Text` of
`get_text`. Error: `SetUnknownOption`.
