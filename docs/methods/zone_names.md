# Methods: zone_names

Source: `src/zone/names.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## parse_offset_text

Calculates: the seconds of an offset text. Steps: a sign `+` or `-`; the rest is `hh`, `hhmm`, `hhmmss` (2, 4 or 6 digits) or parts split at `:` (1 to 3 parts); each part is exactly two digits; hour at most 23, minute and second at most 59; result = sign x (h x 3600 + m x 60 + s). `None` for another form.

## offset_of_numbers

Calculates: the seconds of three numbers (hours, minutes, seconds). Steps: a list that is not three numbers gives `None`; mixed signs give `None`; |h| at most 23, |m| and |s| at most 59; the sum h x 3600 + m x 60 + s must fit in `i32`.

## ZoneNames new

Calculates: a name service. Steps: all canonical zones are loaded; a map from the lower-case name to the real name is built for zones and links (and `z` for `Z`); the abbreviations of all zone types except `LMT` and non-alphabetic ones are collected; empty aliases and preferences; configured zone is the default zone. No error.

## ZoneNames configured_zone

Calculates: the configured zone name. Steps: the stored text. No error.

## ZoneNames set_configured_zone

Calculates: sets the configured zone. Steps: `lookup_name`; the zone `Z` is refused; true when set, false otherwise.

## ZoneNames has_offset_preference

Calculates: whether a preference exists for an offset. Steps: any key of the offset preferences with that offset. No error.

## ZoneNames lookup_name

Calculates: the real zone name of a text. Steps: lower-case; an alias wins over a name or link of the data. `None` when unknown.

## ZoneNames define_alias

Calculates: defines or removes an alias. Steps: the first argument must be text; `reset` clears all aliases; a reset second argument removes that alias; else the target must be a known name (`lookup_name`) and the alias maps to the real zone. False when an argument or target is not valid.

## ZoneNames set_abbreviation_preference

Calculates: sets the zones preferred for an abbreviation. Steps: unknown abbreviation is rejected (code 1); `reset` clears all; a reset second argument removes that abbreviation; each further argument must be a known zone (code 2) that has used the abbreviation (code 3); duplicates are dropped; the list is stored. Result: an outcome (accepted, reset accepted, or rejected with code, reason and item).

## ZoneNames set_offset_preference

Calculates: sets the zones preferred for an offset. Steps: the offset is read from a text (`parse_offset_text`) or three numbers (`offset_of_numbers`), else rejected (code 9); a reset first argument clears all, a reset second argument removes that offset; an optional kind word (`std`, `dst`, `stdonly`, `dstonly`) restricts the kind; an offset that no zone uses is rejected (code 1), one that no zone uses with that kind is rejected (code 2); the zones named after are checked and stored. Result: an outcome.

## ZoneNames resolve_all

Calculates: the zones that fit a list of arguments. Steps: each argument is classified (name, abbreviation, offset, daylight flag, date); one name, one offset, one flag and one date at most and one abbreviation at most, else `Unrecognized`; an offset that no zone uses is `Unrecognized`; an alias gives its zone alone; the candidates come from the name, else the abbreviation, else the offset, else the configured zone; the candidates are filtered by `zone_matches` (abbreviation, offset and kind, checked on the periods at the date when one is given, else on all types). Result: `Zones` (maybe none) or `Unrecognized`.

## ZoneNames resolve_first

Calculates: the first zone of `resolve_all`. Steps: `Zones` gives the first or `None`; `Unrecognized` gives `ParseUnrecognized`. Error: `ParseUnrecognized`.

## ZoneNames uses_abbreviation

Calculates: whether a zone other than a link of that name shows the abbreviation in some period. Steps: scan the zones; skip a zone whose name equals the abbreviation (case blind); test each type of the zone for the abbreviation.

## ZoneNames abbreviation_fits_offset

Calculates: whether a zone that shows the abbreviation also has a period with the given offset in seconds. Steps: scan the zones; skip a zone whose name equals the abbreviation; the zone needs one type with the abbreviation and one type with the offset.

## ZoneNames zones_showing

Calculates: the zones that show the abbreviation at a UTC instant. Steps: take all zones in the default order; drop a name equal to the abbreviation; keep a zone whose period at the instant has the abbreviation.
