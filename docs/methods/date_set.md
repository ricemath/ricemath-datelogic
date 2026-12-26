# Methods: date_set

Source: `src/date_set.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## DateValue from_civil

Calculates: the value (zone, fields, UTC instant) of civil `fields` `[y, m, d, h, mi, s]` in `zone`.
Equation: `wall = days(y, m, d) * 86400 + h * 3600 + mi * 60 + s`; `utc = wall - utoff` (seconds), with `utoff` of the zone period at `wall`.
Steps: (1) check the date (`valid_date`) and the clock (`valid_clock`; hour 24 only with minute and second 0); (2) `epoch_from_fields` of the date at 00:00:00; (3) add the clock; (4) `period_at_wall(zone, wall, prefer_dst)`: for a wall time that the zone shows twice, `prefer_dst` picks the daylight-saving occurrence; (5) subtract the offset; (6) check that `utc` is in `FIRST_START` to `LAST_END`.
Errors: `SetInvalidDate` for any failed step, also for a skipped wall time and an unknown zone.
Source: the zone periods are from the IANA data (AGENTS.md, section 1). The rest is a definition.

## DateValue from_parsed

Calculates: the value of a parsed text (`Parsed`).
Steps: (1) `wall` = seconds of `parsed.fields`; (2) the period of `parsed.zone` at `wall` (daylight-saving occurrence first); (3) `utc = wall - utoff`; (4) the zone of the value is `parsed.source_zone` when the text has one, else `parsed.zone`; (5) the fields are the fields of `utc` in that zone (`fields_in`).
Errors: `SetInvalidDate` when the fields give no instant or the zone has no period.

## DateValue zone

Calculates: the zone name of the value. Steps: returns the stored text. No error.

## DateValue fields

Calculates: the civil fields `[y, m, d, h, mi, s]` in the zone of the value. Steps: returns the stored array. No error.

## DateValue epoch_seconds

Calculates: the instant in seconds (UTC) from 1970-01-01T00:00:00. Steps: returns the stored `utc`. No error.

## DateValue fields_in

Calculates: the civil fields of the instant in another `zone`.
Steps: one call of the zone function `fields_in(zone, utc)`: the period of the zone at `utc`, then `utc + utoff` split into fields.
Errors: `SetInvalidDate` for an unknown zone or an instant outside the zone data.

## DateValue utc_fields

Calculates: the civil fields of the instant in UTC. Steps: `fields_of(utc)` (the day split of the calendar). No error.

## DateValue compact

Calculates: the text `YYYYMMDDHH:MM:SS` of the civil fields.
Definition: `format!("{y:04}{m:02}{d:02}{h:02}:{mi:02}:{s:02}")`. No error.

## DateValue with_field

Calculates: the value with one field changed; the other fields stay.
Steps: (1) fields of the instant in the zone of the value; (2) `field_index` of `field` (`y`, `m`, `d`, `h`, `mn`, `s`, any letter case); (3) replace that field; (4) check date and clock (hour 0 to 23); (5) `from_civil(zone, fields, flag != Some(0))`, so a wall time that occurs twice takes daylight saving unless the flag is 0.
Errors: `SetUnknownField` for another name; `SetInvalidDate` for a value that makes no date or a skipped wall time.

## DateValue with_field_text

Calculates: like `with_field`, for the text requests.
Steps: (1) as `with_field`, steps 1 and 2; (2) the value must be in the range of the field (year 1 to 9999, month 1 to 12, day 1 to the days of the month, hour 0 to 24, minute and second 0 to 59); (3) replace the field; (4) when the date does not exist after a year change (February 29 of a common year) the text keeps the fields; otherwise the value is made as in `with_field` with the hour 24 allowed.
Errors: `SetUnknownField`; `SetInvalidDateArgument` for a value outside the range of its field; `SetInvalidDate` for a skipped time.

## replace

Calculates: one change request on a value (`date`, `time`, `zone`, `zdate` or a field name).
Steps: (1) no selector gives `SetUnknownField`; (2) the selector is lower-cased; (3) a selector that is not `date` or `zdate` must be a field name, `time` or `zone`, else `SetUnknownField`; (4) for these, `Current::Unset` gives `Ok(None)` and `Current::Failed(e)` gives `Err(e)`; (5) the selector then picks the change of the whole date, the clock, the zone, the zone with a date, or one field, with the typed arguments (`SetArg`).
Errors: see the rustdoc. Where the scenarios are silent the module comment gives the decisions (year range, flag type, occurrence choice).



## from_utc

Calculates: Makes a date value from an instant (seconds from 1970-01-01 UTC) seen in a named zone; the local fields come from the zone offset at that instant. An unknown zone or an instant outside the supported range gives `SetInvalidDate`.

## in_zone

Calculates: Shows the same instant in another zone: it does `from_utc` with the instant of the value, so only the zone and the local fields change.
