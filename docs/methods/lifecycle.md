# Lifecycle

Methods of `src/lifecycle.rs`. Gap: no published source; the behavior is from the scenarios.

## parse_date_only

Calculates: Reads a date from a text and keeps the clock of the value. Without a value the clock is midnight. A value that is not a date, or a text that is not read, gives an error.

## change_zone

Calculates: Shows the value in another zone. The first reading becomes the wall time there. Without a value, with an unknown zone, or when the instant has no period in the zone, it gives an error.
