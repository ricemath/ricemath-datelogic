# Date set

Methods of `src/date_set.rs`. Gap: no published source; the rules are from the scenarios and the IANA zone data.

## from_utc

Calculates: Makes a date value from an instant (seconds from 1970-01-01 UTC) seen in a named zone; the local fields come from the zone offset at that instant. An unknown zone or an instant outside the supported range gives `SetInvalidDate`.

## in_zone

Calculates: Shows the same instant in another zone: it does `from_utc` with the instant of the value, so only the zone and the local fields change.
