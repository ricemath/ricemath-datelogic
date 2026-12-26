# Methods: zone_period

Source: `src/zone/period.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Period wall_start

Calculates: the first local second of a period. Steps: utc_start + utoff. No error.

## Period wall_end

Calculates: the last local second of a period. Steps: utc_end + utoff. No error.

## epoch_from_fields

Calculates: the UTC seconds of six fields. Steps: a list of another length, a year outside -100000 to 100000, a month outside 1 to 12, a day that the month does not have (leap year rule of the Gregorian calendar), or a clock outside 00:00:00 to 23:59:59 is an error; days from 1970-01-01 by `days_from_civil` (era of 400 years, 146097 days) x 86400 plus the clock. Error: `ParseInvalidDate`.

## parse_shown

Calculates: the seconds of the text `YYYY-MM-DD HH:MM:SS`. Steps: split at the first space; the date at `-` and the clock at `:` must give six parts of 1 to 6 ASCII digits; the year must be 1 to 9999; then `epoch_from_fields`. Errors: `ParseUnrecognized` for another form; `ParseInvalidDate` for a year outside 1 to 9999 or a date or clock that does not exist.

## shown

Calculates: the text `YYYY-MM-DD HH:MM:SS` of UTC seconds. Steps: floor division by 86400 gives the day and the rest; `civil_from_days` gives year, month and day; the text has a year of at least 4 digits. No error.

## fields_of

Calculates: six fields of seconds. Steps: as `shown`, but the six numbers are returned. No error.

## offset_text

Calculates: an offset as `+HH:MM:SS`. Steps: the sign from the sign of the offset; hours, minutes and seconds of its absolute value with two digits each. No error.

## offset_compact

Calculates: an offset as `+HHMM`, or `+HHMMSS` when it has seconds. Steps: as `offset_text` without colons; the seconds part only when the absolute value is not a multiple of 60. No error.

## period_at_utc

Calculates: the period that holds a UTC second. Steps: the zone is loaded (`ParseUnknownZone` when unknown); an instant before 0001-01-02 00:00:00 or after 9999-12-31 00:00:00 gives `None`; the first period of `periods_overlapping` for that single second. Error: `ParseUnknownZone`.

## period_at_wall

Calculates: the period that holds a wall time. Steps: the periods that overlap the window wall -2 days to wall +2 days are filtered to those with wall_start <= wall <= wall_end; none for a skipped time, two for a repeated time; the first with a daylight flag equal to `prefer_dst` is chosen, else the last. Error: `ParseUnknownZone`.

## periods_beginning

Calculates: the periods that start in the UTC years start..=end. Steps: a year outside 1 to 20000 gives `DatesOutOfRange`; a start year after the end year gives an empty list; the limits are the start of the start year (or the first period) and the last second of the end year; the overlapping periods are kept when their start is inside the limits. Errors: `ParseUnknownZone`, `DatesOutOfRange`.

## periods_intersecting

Calculates: the periods that overlap a UTC year. Steps: year check 1 to 20000; `periods_overlapping` over the year, including a period that began before it. Errors: `ParseUnknownZone`, `DatesOutOfRange`.

## periods_at_wall_in

Calculates: the periods of a loaded zone that show a wall time. Steps: as `period_at_wall` but all of them are returned: none, one or two. No error.
