
## read_interval

Calculates: an interval from text, optionally converted to a named type.
Steps: `Interval::parse` with default options and the given schedule; the result goes to `convert_named`. Errors: the parse error of the text; `SetInvalidArguments` for an unknown type name.

## convert_named

Calculates: an interval converted to the type that a name gives.
Steps: `None` returns the value unchanged; the empty name selects `Kind::Approx`; any other name goes through `Kind::from_name` (letter case ignored by that function) and `Interval::convert` with the schedule. Error: `SetInvalidArguments` for an unknown name.

## read_interval_words

Calculates: the longest first part of a word list that is an interval, and the text of the words that remain.
Steps: for `used` from the full length down to 1, join the first `used` words with one blank and parse them as an interval. The first success returns the interval and the joined remaining words. If none succeeds, the error of the full list is returned; an empty list gives `ParseEmpty`.

## date_mode

Calculates: the calculation mode that a call argument selects.
Steps: no argument or `"0"` gives Exact, `"1"` Approx, `"2"` BusinessApprox, `"3"` Business; any other text is lower-cased (ASCII) and read by `CalcMode::from_name`. Error: `CalculateUnusableOperand`.

## check_interval_mode

Calculates: whether a mode argument agrees with the modes of the intervals of a call.
Steps: no argument is accepted; `"0"` and `"1"` need every interval in `Mode::Standard`; `"2"` and `"3"` need `Mode::Business`; any other argument is an error. Error: `CalculateUnusableOperand`.

## check_operand

Calculates: whether an interval can be an operand of a call.
Steps: an interval of kind `Estimated` gives `CalculateUnusableOperand`; all others are accepted.
