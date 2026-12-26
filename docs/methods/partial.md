
## Stored from_parsed

Calculates: the stored value of a complete parse. Steps: the UTC instant of the parse, and the zone of the text when it has one, else the local zone as a named zone. No error.

## Stored civil

Calculates: the civil fields in the zone of the value. Steps: the offset of the zone at the instant (a fixed offset, or the period of a named zone) is added to the instant and split into six fields. `None` when the zone has no period.

## Stored with_field

Calculates: the value with one civil field replaced. Steps: the name (`y`, `m`, `d`, `h`, `mn`, `s`) selects the field; the civil fields get the new value; they must survive a round trip through epoch seconds (so the date exists); the instant is found in the zone of the value (a repeated hour takes the smaller offset, or the period of the named abbreviation). Errors: `SetUnknownField`, `ValueNoValue` (no period), `SetInvalidDate` (no such date, or the zone skips the time).

## Stored converted

Calculates: the same instant in another zone. Steps: the zone data must load; the stored zone is replaced by that named zone. Error: `ConvertUnknownZone`.

## Stored utc_fields

Calculates: the six civil fields of the instant in UTC. Steps: the epoch seconds are split into date and clock fields. No error.

## Stored local_fields

Calculates: the six civil fields of the instant in a given zone. Steps: the period of the zone at the instant gives the offset, which is added before the split. Error: `ParseInvalidInZone`.

## Stored zone_label

Calculates: the text `ABBR|+HHMM` of the zone at the instant. Steps: the abbreviation (for a fixed offset the sign and two or four digits) and the compact offset. `None` when the zone has no period.

## parse_date_only

Calculates: a stored value from date-only text, with the clock of the current value (midnight without one) in the local zone. Steps: `None`, empty and `0` are `DateOnlyEmpty`; the duration and holiday forms are switched off; the text is normalised and split, a trailing point is removed from a day number where the language has the ordinal point; a zone part or a time part makes the text unrecognised; the rest is read as a date; the wall time of that date and the clock is converted to an instant in the local zone. Errors: `DateOnlyEmpty`, `DateOnlyUnrecognized`, `DateOnlyInvalidDate`, `DateOnlyInvalidInZone`.

## parse_time_only

Calculates: a stored value from time-only text, with the date of the current value (the date of the clock without one). Steps: `None`, empty and `0` are `TimeOnlyEmpty`; `a.m.` and `p.m.` become `am`, `pm`; `noon` and `midnight` are refused when the option `other` is on; a zone part is taken out; a single digit group with a zone is refused; a single chunk is first read as an ISO time with a decimal fraction (a fraction of hours or minutes gives whole seconds, rounded down), else as a time with a minute fraction converted to seconds; the time must be valid and `24:00:00` becomes `00:00:00` of the same date; the instant is found in the zone of the text or the local zone. Errors: `TimeOnlyEmpty`, `TimeOnlyUnrecognized`, `TimeOnlyInvalidDate`, `TimeOnlyInvalidInZone`.

## parse_prefix

Calculates: a parse from the start of a token list and the number of tokens used. Steps: for a count from all tokens down to 1, the first tokens (an absent token is empty) are joined with blanks and read by `parse_instant`; if that fails and the first token is a single letter that is a military zone letter (letters A to I and K to M are -1 to -12 hours, N to Y +1 to +12, Z is 0), the other tokens plus that offset are read. The first success returns the parse and the count; no success returns `None` and 0.
