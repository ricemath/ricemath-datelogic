# Methods: events

Each section is the method of one public function of `src/events.rs`.

## EventSet with_clock_lengths

Calculates: an event set like `EventSet::new`, with two differences that the `edge-business`
scenarios need (see `docs/DIFFERENCES.md`, DL-61). Steps: a start with a length written as a clock
`H:M:S` (for example `2040-06-01 10:00:00 ; 2:00:00`) is read as a length of that many hours, minutes
and seconds, and a short length `+H:M:S` counts hours, minutes and seconds; and a state change exactly at
the end of a span is listed by `states`. `EventSet::new` skips such a definition and does not list the
change. A definition that cannot be read is skipped, as in `EventSet::new`. The function is a
definition: it only selects the reading of lengths and spans.
