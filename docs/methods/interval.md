# Methods: interval

Source: `src/interval.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Calc from_name

Calculates: the calculation of a name. Definition: `exact`, `semi` and `approx` give `Exact`, `Semi`, `Approx`; any other text gives `None`. Letter case matters here.

## Mode name

Calculates: the name of a mode: `standard` or `business`. Steps: one `match`.

## Kind name

Calculates: the name of a type: `exact`, `semi`, `approx` or `estimated`. Steps: one `match`.

## Kind from_name

Calculates: the type of a name, ignoring letter case. Steps: `to_ascii_lowercase`, then one `match`; `None` for another text.

## Schedule new

Calculates: a business schedule. Range: the day is 1 to 86 400 seconds and the week has 1 to 7 working days. Error: `SetInvalidArguments` outside the range.

## Schedule standard_week

Calculates: the schedule Monday to Friday, 09:00 to 17:00. Definition: `day_seconds = 28800` (8 h), `week_days = 5`.

## Schedule day_seconds

Calculates: the seconds of one business day. Steps: returns the stored value.

## Schedule week_days

Calculates: the number of work days of a business week. Steps: returns the stored value.

## Interval zero

Calculates: the interval of zero length. Definition: seven fields `0`, mode standard, type exact.

## Interval new

Calculates: an interval of fields `[year, month, week, day, hour, minute, second]`, mode and type. Steps: `within` checks every field (limit 10^15); the type exact or semi needs year and month 0. Error: `SetInvalidArguments`.

## Interval fields

Calculates: the seven fields. Steps: returns the stored array.

## Interval mode

Calculates: the mode. Steps: returns the stored value.

## Interval kind

Calculates: the type. Steps: returns the stored value.

## Interval field_text

Calculates: the fields as `y:M:w:d:h:m:s`. Definition: the seven numbers with their signs, joined by `:`.

## Interval text

Calculates: the fields as text as `set` shows them.
Steps: take the sign of the first field that is not zero; a later field with the same sign is shown without sign (absolute value); a field with the other sign keeps its sign; the fields are joined by `:`.

## Interval text_carry

Calculates: the fields as text of a calculation.
Steps: keep a flag `negative` (start false). A field that is not zero and has a sign different from the flag changes the flag; it is shown with `-` when negative and with `+` when it changes to plus. All other fields are shown as absolute values. The fields are joined by `:`.

## Interval parse

Calculates: an interval from text with the English words. Steps: `parse_words` with `WordTable::english()`. Errors: as `parse_words`.

## Interval parse_words

Calculates: an interval from text in the language of a word table.
Steps: (1) `words_to_english` of the tokens; (2) lower-case, commas to spaces; no token gives `ParseEmptyDuration`; (3) a trailing `from now` or `later` keeps the sign, a trailing `ago` negates; a leading `in` is removed; (4) a leading `exactly` or `approximately` sets a qualifier; the word `business` selects the business mode (not with a qualifier); (5) a token with `:` or a single whole number is read as colon fields (`read_colons`, filled from the right), else as words (`read_words`, units in falling order, each once); (6) the mode word of the options must not conflict; (7) fractions are spread to lower units (`spread_fractions`); (8) negate; `within` limit; (9) the type is the default of the fields, `Estimated` when a fraction was given, or the type of the options; (10) normalize unless `no_normalize`.
Errors: `ParseEmptyDuration`; `ParseInvalidDuration` for everything else that is not an interval.

## Interval normalized

Calculates: the fields in the usual form.
Equation: `months = 12 * year + month`; `year = months / 12`, `month = months % 12` (truncating division). The part below the weeks is one signed total of seconds `total = (7 * week + day) * 86400 + 3600 * h + 60 * mi + s` (standard) or `day * D + clock` with `D` = the day seconds of the schedule (business). The total is split by weeks (7 * 86400, standard and not exact), days (86400, or `D`), hours, minutes and seconds with truncating division.
Special case: an exact standard interval keeps its days and weeks, and only the clock is carried.
Error: `SetInvalidArguments` when a field no longer fits `i64`.

## Interval length_seconds

Calculates: the length in seconds, truncated toward zero.
Equation: `sum(field_i * unit_i) / den`. Standard units in seconds: year 31 556 952, month 2 629 746, week 604 800, day 86 400, hour 3 600, minute 60, second 1 (`den` = 1). Business: the same multiplied by the working week as `wd * ds` for year and month, and the week, day, hour, minute and second scaled to the 604 800 s week so that `den = 604 800`. Integer arithmetic in `i128`.

## Interval with_default_kind

Calculates: the interval with the type that its fields give without a choice. Steps: `default_kind(fields, mode)`.

## Interval with_fields

Calculates: this interval with other fields, the mode kept and the default type of the new fields. Error: `SetInvalidArguments` when a field is too large.

## Interval change

Calculates: the interval changed by entries (name and value), as `set` of the specification.
Steps: (1) a name twice is an error; (2) for each entry: `delta`, `normal`, `business`, `standard` take a list of seven numbers (a fraction is split off); `mode` and `type` take a text; `nonorm` takes a number; any other name is a field; (3) a full list with a field or with another list, or a mode twice, is an error; (4) check the limit; (5) fractions are spread to lower units and the type becomes estimated; (6) normalize unless `nonorm`; (7) apply the type, or fall back to approx when years or months appear in an exact or semi type; (8) exact or semi with years or months is an error.
Errors: `SetInvalidArguments`, `SetUnknownField`, `SetUnknownMode`, `SetNonNumericField`, `SetNonNumericOption`.

## Interval convert

Calculates: the interval in another type.
Steps: `total` = the length in seconds. Exact: standard gives hours, minutes, seconds; business gives days (`total / D`) and the clock of the rest. Semi: `days = total / D`, weeks = `days / week_days`, days = `days % week_days`, then the clock. Approx from a non-estimated interval: only the type changes, then normalize. Approx from an estimated interval: the length in floating point seconds, cut toward zero, then split as semi. Estimated: the fields are read through floating point unit lengths (year 31 556 952 s, month 2 629 746 s; business: `365.2425 * wd / 7` days a year) and split again with truncation.
No error; a field that does not fit `i64` becomes 0.

## Interval combine

Calculates: the sum or difference of two intervals.
Equation: `field_i = a_i + b_i` or `a_i - b_i` for the seven fields (in `i128`, then `i64`). The type is the default of the result; the result is normalized when `normalize` is true.
Errors: `CalculateUnusableOperand` when the modes differ; `SetInvalidArguments` when a field no longer fits.

## Interval compare

Calculates: -1, 0 or 1 for the order of the lengths in seconds (`length_seconds` of both, same mode). Error: `CalculateUnusableOperand` when the modes differ.

## Interval render

Calculates: the text of a pattern for the interval.
Steps: copy text; `%%` is one percent sign; `%yv` gives one field; `%` unit range (for example `%dhs`) gives the length of the fields of the range in the unit; `%Dt` and `%D` range give the fields as colon list; flags `+`, `<`, `>`, `0`, a width and a `.` precision. Text that is not a directive is kept. Calls `render_inner` without the extra forms.

## Interval render_with

Calculates: like `render`, with the two-letter forms of the one-call function.
Steps: `render_inner` with `calc` and `decimals`: after `%` and a unit letter, `v` is the field, `d` the field and the lower fields, `h` the higher fields and the field, `t` all fields, in the unit of the first letter. `calc` decides which fields count together (see `Calc`). `decimals` is the number of decimals of `d`, `h`, `t`.
