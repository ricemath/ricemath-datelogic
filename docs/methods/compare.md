# Methods: compare

Source: `src/compare.rs`. A result is −1, 0 or 1.

## compare_texts

Calculates: the order of two date texts. Steps: read both with `parse_instant` in the local zone of the
context (the first text first); compare the six-field arrays `[year, month, day, hour, minute, second]`
from the first field to the last (lexicographic order, which is time order for valid dates). Error: the
parse error of the first text that cannot be read.

## compare_fields

Calculates: the order of two six-field collections. Definition: lexicographic order on the fields;
the fields are not checked as a date. Error: `SetInvalidArguments` when a collection has not 6 fields.

## compare_durations

Calculates: the order of the lengths of two durations. Steps: call `Interval::compare` with the
schedule. Error: `CalculateUnusableOperand` when the modes differ. Gap: the length comparison is in
`src/interval.rs`, which has its own section in a later part.
