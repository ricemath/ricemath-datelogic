# Methods: zone_events

Source: `src/zone_events.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## load

Calculates: the events of a list of (definition, name). Steps: a definition is a date text, optionally followed by `;` and a length `N unit` (second, minute, hour, day or week, plural allowed, N above 0); the date is read with `parse_instant`; a date with a `:` is an event from that second, default length 1 hour; a date with no `:` starts at midnight, default length 1 day; a definition that cannot be read or has a bad length is skipped. `end` = start + length. The order of the list is kept. No error.

## active_at

Calculates: the events that are active at a local time. Steps: the events with start <= time < end, in the order of definition. No error.

## changes

Calculates: the names of the active events at each time where the set changes in from..=to. Steps: the times are `from` and every start or end inside (from, to]; they are sorted and made unique; at each time the names of `active_at` are taken; an entry is made when the names differ from the earlier set (the first set is compared with the empty set, so an empty first set gives no entry). No error.

## seconds_of

Calculates: the local seconds of six fields. Steps: `epoch_from_fields` of the zone module; `None` for fields that do not exist.

## fields_from

Calculates: six fields of local seconds. Steps: `fields_of` of the zone module. No error.
