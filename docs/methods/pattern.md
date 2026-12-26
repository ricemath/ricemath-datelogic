
## parse_with_pattern

Calculates: a date-time value from text, read with a pattern that is a regular expression with percent directives (rules in the module documentation).
Steps: a pattern or text of more than `MAX_LENGTH` characters is `PatternUnrecognized`; the pattern is compiled (US month order from the context) and its directive letters are checked; an empty text or `0` is `PatternEmpty`. The matcher then tries each start position of the text in turn (no anchors) with a backtracking search that has a step limit; the first match gives the captures. Text after an epoch-seconds capture is refused; an epoch count together with a read zone text is `PatternErrorUnknownZone`. The captures are evaluated to the value with the context (zone offsets from the zone data). No match gives `Failure::NoMatch`; an invalid regular expression gives `Failure::InvalidRegex`; other errors are `pattern-error/...` (bad pattern) or `pattern/...` (impossible value). No input panics.
