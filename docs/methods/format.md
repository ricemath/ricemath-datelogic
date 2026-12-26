# Methods: format

Source: `src/format.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Moment from_parsed

Calculates: the moment (fields, zone, UTC instant, offsets) of a parsed date.
Steps: a text with a zone name gives its own instant: the period of the zone at `parsed.utc`. Otherwise the period at the wall time (a wall time that occurs twice takes standard time) and `utc = wall - utoff`.
Errors: `ParseInvalidInZone` when the zone has no period for the time; the zone errors of the zone data.

## render

Calculates: the text of a `pattern` for a `moment`.
Steps: (1) weekday of the date; (2) week rules from the settings (`week_of`, `sunday_week_of`); (3) the `posixdirectives` setting; (4) read the pattern by character: a `%` directive is built by the renderer from the fields and the word table (names, am/pm, ordinal); a part that is not a directive stays as it is.
No error: the function never fails.
