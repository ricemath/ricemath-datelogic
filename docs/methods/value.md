# Methods: value

Source: `src/value.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Instant from_epoch_seconds

Calculates: an instant from epoch seconds. Steps: `calendar::civil_from_epoch(seconds)` checks the range (years 1 to 9999); the seconds are kept. Error: `SetInvalidArguments` outside the range.

## Instant parse_shown_utc

Calculates: an instant from `YYYY-MM-DD HH:MM:SS Etc/UTC`. Steps: split at spaces into exactly three parts; the zone must be `Etc/UTC`; date at `-` and clock at `:` into three numbers each (parsed as `i64`); `calendar::epoch_seconds`. Errors: `ParseUnrecognized` for another form; `ParseInvalidDate` for a date or time that does not exist.

## Instant epoch_seconds

Calculates: the epoch seconds of the instant. Steps: the stored value. No error.

## Instant utc_fields

Calculates: the UTC fields. Steps: `calendar::civil_from_epoch`; the fields 1-1-1 00:00:00 when it fails (cannot occur for a value made by the constructors). No error.
