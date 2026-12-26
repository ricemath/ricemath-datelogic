# Methods: zone_data

Source: `src/zone/data.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## release

Calculates: the IANA release of the data (for example `2026c`). Steps: the field after `V<TAB>` in the generated data text; empty when missing. No error.

## source_checksum

Calculates: the SHA-256 that the generator recorded for the source files. Steps: the field after `S<TAB>`; empty when missing. No error.

## link_target

Calculates: the target of a link name. Steps: a name with other characters than letters, digits and `/ _ + -`, or empty or over 64 bytes, gives `None`; else the first line `L<TAB>alias<TAB>target` with that alias. `None` when the name is not a link.

## names

Calculates: all zone and link names. Steps: every line that starts with `Z<TAB>` or `L<TAB>`, the first field, in file order. No error.

## load_zone

Calculates: a zone by name. Steps: the name must be a plain name (see `link_target`); the record `Z<TAB>name` is decoded (name, footer or `-`, types `utoff,dst,abbr` joined by `;`, changes `utc,index` joined by `;`); a link is followed up to `MAX_LINK_DEPTH` times. The name is case sensitive. Error: `ParseUnknownZone` for an unknown or damaged record.

## load_zone_shared

Calculates: the same result as `load_zone`, read one time and kept for the next call with the same name. Steps: look the name up in a table of loaded zones; when it is not there, call `load_zone` and store the result. Errors: the same as `load_zone`; an error is not stored.

## ZoneData type_at

Calculates: the local time type at a UTC second. Steps: a binary search (`partition_point`) for the last change at or before the second; before the first change the first type; the footer rule is not used here. No error.

## all_zones

Calculates: all canonical zones. Steps: every `Z<TAB>` record is decoded; a damaged record is left out. No error.
