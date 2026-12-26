
## FieldKind from_name

Calculates: the kind of a field list from its name. Steps: the exact names `date`, `time`, `hms`, `offset`, `delta`, `business` give the kinds; any other name gives `None`. No error.

## BusinessDay from_context

Calculates: the hours of a business day and the days of a business week from the settings. Equation: day hours = 24 if `businessdayallhours` is `1`, else `(end - start) / 60` with start and end the minutes of `businessdaystart` and `businessdayend` (`H` or `H:M`), integer division; a value below 1 or an unreadable setting gives 8. Week days = `((end - start) mod 7) + 1` from `businessweekstart` and `businessweekend` (non-negative remainder), 5 when unreadable. No error.

## split_fields

Calculates: the ordered whole-number fields of the text of a value. Steps: by kind, the date, clock (`hms`), offset (clock with a sign), time and the two duration readers (`delta`, `business`) split the text; a time or duration is normalised with carries unless `no_normalize` is set. Text that is not valid for the kind gives `None`. No error.

## join_fields

Calculates: the text of a value from its ordered fields. Steps: by kind; a date needs six whole fields (year at most 9999, other fields at most 99) and is written with `date_text`; a clock or offset takes at most three whole fields (offset: hours at most 23, minutes and seconds at most 59, one sign for all fields); a time or duration is joined with carries unless `no_normalize` is set. `Missing` counts as 0; a float or text field is not whole. An invalid list gives `Ok(None)`. Error: `SetNonNumericField` for a date with a field that is not a whole number.

## date_text

Calculates: the text of six date fields in the stored form. Steps: `Compact` is `YYYYMMDDHH:MM:SS`, `Digits` is `YYYYMMDDHHMMSS`, `Dashed` is `YYYY-MM-DD-HH:MM:SS`; each field is zero-padded (year to four digits, others to two). No error.

## read_date

Calculates: the six fields and the stored text of a date text. Steps: `parse_instant` with the English words; an empty or unrecognised text becomes `ValueNoValue`; the UTC instant is the wall time minus the offset of the parsed zone; the selector `local` keeps the parsed fields, `gmt` gives the UTC fields, and no or another selector gives the fields in the zone of the text (an explicit offset, a source zone, else the parsed fields); the text form follows the setting `serializedform` (1 digits, 2 dashed, else compact). Errors: the parse errors, `ParseInvalidInZone`.

## read_duration

Calculates: the fields and the text of a duration text. Steps: the text is lower-cased and the word `business` is removed (it selects the business day). A single token of digits and `: . + -` is read as colon fields with fractions, spread into 7 fields with a day of 24 hours (or the business day hours) and normalised without carrying hours to days. Other text is read by the interval grammar with a schedule of that day length. Errors: `ParseEmptyDuration`, `ParseNonNumericField` (an empty field between colons), `ParseInvalidDuration`.
