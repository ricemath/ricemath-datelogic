# Methods: edge_calendar

Source: `src/edge_calendar.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## civil_fields

Calculates: six fields from the text `Y-M-D` or `Y-M-D h:m:s`. Steps: split at the first space into date and clock; a leading `-` on the date makes the year negative; split the date at `-` into three numbers; a part must be 1 to 9 ASCII digits; with a clock, split at `:` into three numbers (hour, minute, second), else the clock is 0:0:0; a fourth part gives an error. The fields are not checked as a date. Error: `ParseUnrecognized` for any other form.

## weekday_name

Calculates: the English name of a weekday number. Definition: number 1 is Monday and 7 is Sunday; the name is the entry of the fixed list `WEEKDAYS` at index number-1. Error: `SetInvalidArguments` outside 1 to 7 (also for an overflow of number-1).

## weekday_number

Calculates: the number 1 to 7 of an English weekday name. Steps: find the position in `WEEKDAYS` with a comparison that ignores ASCII case; the number is position+1. Error: `SetInvalidArguments` for another word.

## shown

Calculates: the text of six fields. Steps: `YYYY-MM-DD` (year padded to 4 digits, month and day to 2); with `with_clock` true the text ` hh:mm:ss` follows. No error and no check of the fields.

## ordinal_date

Calculates: the date of day number `day` of `year`, and the clock of the fraction of the day. Steps: a value that is not finite is an error; `whole` = floor(day); a whole outside 1 to 366 gives `None`; `calendar::date_of_ordinal(year, whole)` gives month and day (an error there gives `None`, for example day 366 of a common year); the clock seconds are floor(fraction x 86400 + 1e-6) (cut, not rounded; the small term removes the binary error), split into hour, minute, second. The flag of the result is true when the fraction is above 0. Error: `SetInvalidArguments` for NaN or infinity.

## numbered_day

Calculates: the date of a calendar day number. Steps: `calendar::date_of_day_number(number)`; an error gives `None`; a year outside 1 to 9999 gives `None`; the clock is 00:00:00. No error.

## numbered_weekday

Calculates: the n-th weekday of a month, or of the year when `month` is 0. Steps: `calendar::nth_weekday(year, occurrence, weekday, month)` (month 0 becomes `None`); a found date becomes six fields with clock 00:00:00. Errors: those of `calendar::nth_weekday`; `None` when the weekday does not occur so often.

## week_text

Calculates: the text `Y week N` of a date. Steps: `WeekRules::week_pair(year, month, day)` gives the week-year and the week; the text is `{year} week {week}`. Error: `SetInvalidDate` for a date that does not exist.

## week_start_fields

Calculates: the first day of a week as six fields. Steps: `WeekRules::week_start(year, week)` gives year, month, day; the clock is 00:00:00. Errors: those of `WeekRules::week_start`.
