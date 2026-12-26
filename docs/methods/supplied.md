# Methods: supplied

Source: `src/supplied.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## date_text_flags

Calculates: two flags, whether the month and the day were given in a date text. Steps: trim; a `W`/`w` (week form) or a start `---` gives both true; a start `--` gives [true, false] when no further `-` follows, else both true; a text of digits and `-` only: one part of 4 digits gives [false, false], one other part both true, two parts with a 3-digit second part both true, two other parts [true, false], more parts both true; any other text gives both true. No error.

## time_text_flags

Calculates: three flags, whether the hour, minute and second were given in a text with a time of day. Steps: words `noon` and `midnight` give all true; a word with `:` (after a `T` when present) gives hour and minute true and the second true when it has three `:` parts, all true when a `.` or `,` fraction follows; a word of at most two digits (with `am`/`pm`, or in a text of several words) gives [true, false, false]; a single all-digit word of length 2 gives [true, false, false], of length 4 [true, true, false], other lengths all true; otherwise all true. No error.

## parse_pattern

Calculates: the parse of a text with a pattern of `%Y %m %d %H %M %S %%`. Steps: an empty text is an error; the settings give the state (`state_for`); pattern characters are matched in order: a directive reads at most 4 (`%Y`) or 2 digits, a directive may occur once; other characters must match exactly; the whole text must be used. A pattern with a date directive takes a missing month or day as 1 and a missing year from the clock; a pattern with no date directive takes the date of the clock. A missing time part is 0, unless the pattern has no time directive and the setting `omittedtime` is `curr` with a fixed or running clock (then the clock time). The fields are checked (`epoch_from_fields` round trip, year 1 to 9999, clock range). The result is composed in the zone with the supplied flags. Errors: `PatternEmpty`, `PatternUnrecognized`, `PatternInvalidDate`, `PatternInvalidInZone`.
