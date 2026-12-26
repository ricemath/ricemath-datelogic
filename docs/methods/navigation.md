
## navigate

Calculates: the previous or next local date-time that has a given weekday and/or clock time.
Steps: (1) check the arguments: weekday `None`/0 or 1 to 7, mode 0 to 2, clock fields hour 0 to 24, minute and second 0 to 59, hour 24 only with minute and second 0; a clock of three absent fields becomes `[None, None, 0]` when there is no weekday and no clock when there is one; no weekday and no clock is an error. (2) Convert the start fields to seconds. (3) Build the target seconds of the day: fields before the first given clock field keep the start value, the given fields and those after it are the target or 0; the unit is a day, an hour or a minute by the first given field. (4) With a weekday, test the offsets 0 or 1 (mode 0 starts at 1) to 7 days in the direction and take the first day with that ISO weekday whose date-time is accepted (strict after or before the start; mode 1 also accepts the start itself and any time on the start day). (5) Without a weekday, take the start day if accepted, else one step of the unit in the direction (a whole day, or an hour or minute with carry into the day). (6) Reject years outside 1 to 9999 and a wall time that the zone skips.
Range: years 1 to 9999. Errors: `SetInvalidArguments`, `DatesOutOfRange`, `ParseInvalidInZone`, `ParseInvalidDate`. The rules follow the scenarios in `spec/features/navigation/`.

## read_source

Calculates: the start value of a move from date text.
Steps: `parse_instant` with default options; the zone is the source zone if the text had one, else the parsed zone; the wall fields are converted to epoch seconds, the periods of the parsed zone at that wall time are found (a repeated hour takes the daylight period first) and the instant is shown in local fields of the chosen zone. Errors: those of `parse_instant`; `ParseInvalidInZone` when no period exists.

## utc_seconds

Calculates: the UTC epoch seconds of local fields in a zone.
Steps: hour 24 is read as hour 0 of the same day plus 86 400 s; the wall seconds are found; `period_at_wall` (later reading for a repeated hour) gives the offset, which is subtracted. Errors: `ParseInvalidDate`, `ParseInvalidInZone`, `ParseUnknownZone`.

## weekday_from_text

Calculates: the ISO weekday number 1 to 7 of a weekday word, or a digit.
Steps: first the word table (`weekday_of`); else a text of one character: a digit is returned as its value; a letter must be the first letter of exactly one full weekday name (case ignored), else `None`.
