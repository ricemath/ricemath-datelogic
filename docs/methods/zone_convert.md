# Methods: zone_convert

Source: `src/zone/convert.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Failure code

Calculates: the numeric code of a failure. Steps: `UnknownSource` 2, `UnknownTarget` 3, `InvalidTime` 4. No error.

## convert_zones

Calculates: a wall time moved between two zones. Steps: equal names give the time unchanged with the offset and abbreviation of `period_at_wall` (daylight flag not set); else `convert_places` with two zone places. Errors: `Failure` (see `convert_places`).

## convert_places

Calculates: a wall time moved between two places. Steps: a named zone must be known (`UnknownSource`, `UnknownTarget`); the UTC second is wall - offset for a fixed place, or wall - offset of `period_at_wall(zone, wall, prefer_dst)` for a zone (a skipped time gives `InvalidTime`); the result wall is UTC + offset of the target (a fixed offset, or `period_at_utc`), with the offset, daylight flag and abbreviation of the target. Errors: `Failure`.

## place_of

Calculates: the place that a text names. Steps: an empty text is the local zone; an offset text (`parse_offset_text`) is a fixed place; a name or alias (`lookup_name`) is a zone; else `resolve_all` with the text as an abbreviation gives zones and the first zone that uses the abbreviation at the wall time is taken, else the first zone. `None` when unknown. No error.

## convert_text

Calculates: the converted wall time between two place texts. Steps: `place_of` for both texts, then `convert_places` without daylight preference; `None` for an unknown place or a failure. No error.
