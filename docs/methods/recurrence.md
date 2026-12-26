
## shown

Calculates: the shown text of a civil date. Steps: `YYYY-MM-DD HH:MM:SS` with year to four digits and the other fields to two. No error.

## Frequency parse

Calculates: the interval and the fixed fields of a frequency from the numeric form. Steps: the text has seven colon slots (year, month, week, day, hour, minute, second). Without `*` all seven are interval numbers (all zero becomes a one-second interval). With one leading `*` all seven slots are fixed selectors (a fixed date). With one `*` inside, six tokens are read and the token with `*` is split in two, so the slots before it are intervals and the slots after it are selectors; the first fixed slot follows the last non-zero interval. Interval numbers are at most 9 digits. Selectors are lists of numbers and ranges (`Sel::parse`). `check` then tests the ranges: year 0 to 9999 for a fixed date, month 0 to 12, week within 5 (in a month) or 53, day within 31 or 366 with week 0 or 0 to 7 with a week, hour 0 to 23, minute and second 0 to 59, and the slots between the interval and the selectors must be zero. Error: `ParseInvalidFrequency`.

## Frequency text

Calculates: the normalised numeric text. Steps: a pure interval gives the seven numbers joined with `:`; a fixed date gives `*` and the seven selector texts; otherwise the interval numbers, `*`, the selector texts. No error.

## Frequency is_fixed_date

Calculates: whether the frequency is a fixed date. Steps: the first fixed slot is 0 (no interval). No error.

## parse_words

Calculates: a frequency and an optional year from an English phrase. Steps: the text is lower-cased and split at blanks. The forms that it reads are: `each day`, `every day`, `every N day(s)` (all `0:0:0:N*0:0:0`), `every <ordinal> day of every|each month` and `<ordinal> day of every|each month` (`0:1*0:<n>:0:0:0`), `every <weekday> in|of <month>` (`1*<month>:1,2,3,4,5:<weekday>:0:0:0`), `every <weekday> of every month`, `<ordinal> <weekday> in|of <month>` and `<ordinal> <weekday> of every month`. A tail `in <year>` or `<year>` is allowed on most forms. The numeric text built is read by `Frequency::parse`. Error: `ParseInvalidFrequency` for any other phrase.

## Recurrence new

Calculates: an empty recurrence (no frequency, no anchor, no bounds, no modifiers, no error). No error.

## Recurrence frequency_text

Calculates: the normalised frequency text, or `""`. Steps: `Frequency::text` when a frequency is set. No error.

## Recurrence error

Calculates: the stored error, or `None`.

## Recurrence clear_error

Calculates: nothing; it sets the stored error to none and clears the flag that the error came from a date field. No error.

## Recurrence field

Calculates: one date field (`Anchor`, `Lower`, `Upper`) as stored, or `None`.

## Recurrence effective_anchor

Calculates: the anchor in use. Steps: the anchor if set, else the lower bound.

## Recurrence set_frequency_words

Calculates: the frequency from a phrase in the language of a word table. Steps: the words are translated to English with `words_to_english` (frequency phrases); if the translation is the same, `set_frequency` takes the text, else it takes the joined English words. Error: `ParseInvalidFrequency`.

## Recurrence set_frequency

Calculates: the frequency from the numeric form or an English phrase. Steps: a text with `:` or starting with `*` is numeric (`Frequency::parse`), else `parse_words` with the year of the clock. On success the anchor, bounds, modifiers, index and cursor are cleared and the error is cleared; a phrase with a year sets the lower bound to January 1 00:00:00 and the upper bound to December 31 23:59:59 of that year. On failure the frequency is cleared and the error stored. Error: `ParseInvalidFrequency`.

## Recurrence parse

Calculates: as `set_frequency`; when the recurrence then has no bounds it gets the default range of the settings (`RepeatRange`). Error: `ParseInvalidFrequency`.

## Recurrence parse_serialized

Calculates: a recurrence from the text `frequency*modifiers*anchor*lower*upper*flag`. Steps: the text is split at `*` and each part trimmed; a first part that is empty, or that is numeric and not a seven-slot form, takes the next part as the other half of the frequency; more than five parts after the frequency, or a flag other than empty, `0` or `1`, is refused; the frequency, modifiers and the three dates (read with the given reader) are installed, then the default range is applied; the flag `1` applies the bounds before the modifiers. A refusal stores its error. Errors: the error of the first part that is refused (`ParseInvalidFrequency` and others).

## Recurrence parse_arguments

Calculates: a recurrence from a frequency text and separate arguments: modifiers, anchor, lower bound, upper bound, flag. Steps: a skipped first argument gives no modifiers and shifts the others to lower, upper and one ignored value; a first date value is the anchor; more arguments than allowed are refused; the flag is `1` for the before-modifiers mode. The parts are installed as in `parse_serialized` but leniently: a first text that is no modifier but reads as a date leaves the error and answers `Ok`. Error: the error of the first refused argument.

## Recurrence describe

Calculates: the serialized form. Steps: `frequency*modifiers*anchor*lower*upper`, modifiers with `, ` replaced by `,`, dates as `YYYYMMDDHH:MM:SS` or empty. Without a frequency the result is `""`. No error.

## Recurrence from_function_arguments

Calculates: a recurrence for a one-call function. Steps: no argument is an error; one argument is read by `parse_serialized`; two to five arguments are frequency, anchor, lower bound, upper bound and modifiers (trimmed; empty means absent) and are installed; more than five are an error. Error: `ParseInvalidFrequency` or the error of the refused argument.

## Recurrence set_field

Calculates: one date field. Steps: a change of a bound clears its before-modifiers mark; a good date is stored and the index and cursor are cleared; a failed value clears the field, stores the error and marks it as a date-field error. Error: the error of the value.

## Recurrence set_limit_before_modifiers

Calculates: as `set_field` for a bound, and marks the bound so that the first move compares it with the events before the modifiers change them. The anchor has no such mode. Error: the error of the value.

## Recurrence modifier_text

Calculates: the normalised modifiers in lower case, joined with `, `.

## Recurrence set_modifiers

Calculates: the modifier list. Steps: a first value `+`, or a first name `+` in a single comma list, appends to the stored ones; an empty text clears the list; names are not case sensitive. Several values without a leading `+`, an unknown name, an empty name in a list, or a count out of range are refused and store the error (several values also clear the list; no value keeps it). A change that succeeds clears the anchor. The decisions where the scenarios are silent are in the rustdoc. Error: `ModifiersUnknownModifier`.

## Recurrence nth

Calculates: the event with index `n`, counted from the period of the anchor. Steps: `ready` gives the frequency and anchor (a stored error, no anchor and no bounds, or bounds in reverse order is an error); the frequency finds the nth event; the modifiers are applied and an event that a modifier refuses is no event. Errors: the stored error, `DatesSearchLimit` for an event past year 9999.

## Recurrence step

Calculates: the next or previous event. Steps: the first move starts at the lower bound (next), the upper bound (previous) or the period of the anchor; later moves go on from the stored index (interval frequencies) or cursor (fixed-date and selector frequencies); modifiers are applied and refusing events are skipped (scan limit); the first move that started at a bound must be inside the bounds (or, in the before-modifiers mode, the unmoved event must be). An empty earlier listing of fixed dates gives no event. Errors: `DatesSearchLimit`, `DatesOutOfRange`, and those of `nth`.

## Recurrence dates

Calculates: the events between two limits. Steps: a stored error stops the search (except a date-field error with both limits given); a selector range starting at year 0 is `DatesOutOfRange` and a span in the time slots is `DatesReversedRange`; a missing limit is the stored bound (error `DatesOutOfRange` if none); low after high gives an empty list; without an anchor the lower limit serves; when the modifiers can move events the search window is widened by their reach in days and the moved events are kept if inside the limits (unless the before-modifiers mode is on); with modifiers the events are sorted. An error that ends the search is stored. Errors: as stated.
