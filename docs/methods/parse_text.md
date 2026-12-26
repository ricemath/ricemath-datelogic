
## Options skip

Calculates: switches off one group of date forms by option name. Steps: `skip-iso`, `skip-common`, `skip-weekday`, `skip-special`, `skip-duration`, `skip-holidays` and `skip-other` set the flag of the same group to true and return true; any other name changes nothing and returns false. No error.

## parse_instant

Calculates: the local fields, the zone and the UTC instant of a complete date text. Steps: an empty text or `0` is `ParseEmpty`; with the setting `encoding` ASCII a text with a non-ASCII character is `ParseUnrecognized`; a parse state is made from the clock of the context (the clock fields are local time of the clock zone, converted with the period at that wall time, daylight time preferred when the clock says so), the word table and the options; a language that has a lexicon is translated to English words and the others are read natively; then `State::parse` tries the form groups that the options leave on (ISO, common, weekday, special words, duration, holidays, other) on the normalised text. The forms are in the module documentation and the scenarios. Errors: the `parse` errors of `spec/PROTOCOL.md`, section 1.6.

## read_time_text

Calculates: hour, minute and second from time text. Steps: `HH` (two digits) gives hour only; six digits `HHMMSS` are split in two-digit parts; otherwise two or three two-digit parts split by `:`. The result must pass `valid_time` (`24:00:00` is allowed). Error: `ParseUnrecognized` for any other text.

## replace_time

Calculates: the compact text `YYYYMMDDHH:MM:SS` of the date of a text with a new time. Steps: the time must be valid (`00:00:00` to `24:00:00`); the date text is read with `parse_instant`; its instant is found from the wall fields (daylight period first) and the date is taken in the zone of the text (or the local zone); the new wall time is that date at 00:00:00 plus the time; the zone must have a period at that wall time. Any failure gives `None`.
