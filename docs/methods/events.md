# Methods: events

Source: `src/events.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## EventSet with_clock_lengths

Calculates: an event set like `EventSet::new`, with two differences that the `edge-business`
scenarios need (see `docs/DIFFERENCES.md`, DL-61). Steps: a start with a length written as a clock
`H:M:S` (for example `2040-06-01 10:00:00 ; 2:00:00`) is read as a length of that many hours, minutes
and seconds, and a short length `+H:M:S` counts hours, minutes and seconds; and a state change exactly at
the end of a span is listed by `states`. `EventSet::new` skips such a definition and does not list the
change. A definition that cannot be read is skipped, as in `EventSet::new`. The function is a
definition: it only selects the reading of lengths and spans.

## EventSet new

Calculates: a set of events from definitions `(definition, name)`.
Steps: for each pair `read_shape(definition, ctx, words)` reads the text as a dated shape (start and end) or a recurring shape (frequency, bounds, length); a definition that no form reads is skipped. The settings `env` are kept for the recurrences. No error.

## EventSet len

Calculates: the number of usable definitions. Steps: length of the item list. No error.

## EventSet is_empty

Calculates: whether no definition is usable. Steps: the item list is empty. No error.

## EventSet events

Calculates: the events that touch the span `from` to `to` (UTC seconds, inclusive).
Steps: (1) order `from` and `to`; (2) civil years of both ends; a span of more than `MAX_YEARS` gives `DatesOutOfRange`; (3) a dated shape: for each year (the own year, or `low - 1` to `high`) `instance(start, end, year)` gives one start and end; (4) a recurring shape: set the frequency on a `Recurrence`, take the dates between bounds (and from one day plus the length before `from` up to the end year), each date starts an event of `length` (one hour when none) seconds; with bounds and no length the event has no start; (5) keep an event whose end is at or after `from` and whose start is at or before `to`; (6) more than `MAX_EVENTS` gives `DatesOutOfRange`; (7) sort by (no start last, start, end, name).
Errors: `DatesOutOfRange`.

## EventSet at_instant

Calculates: the events at one second. Steps: `events(at, at)`. Errors: as `events`.

## EventSet states

Calculates: the changes of the active names in a span.
Steps: (1) order the span; (2) `events(from, to)`; none gives an empty list; (3) the change points are every start and every `end + 1` that is inside the span (exclusive), sorted and without doubles; (4) the first state is at `from` with the names active there (an event is active when `start <= t <= end`); (5) when an event has no start and ends at or after `from`, only that first state is returned and its time is `None`; (6) one state for each change point.
Errors: as `events`.

## EventSet totals

Calculates: the seconds of the span for each name, or for each combination of names joined with `+`.
Steps: (1) `states(from, to)`; (2) each state lasts until the time of the next state, the last until `to`; (3) a state of zero or negative length is skipped, and a state with no name is skipped unless `combined`; (4) with `combined` the seconds are added to the key of the names joined with `+`, else to each name.
Errors: as `events`.
