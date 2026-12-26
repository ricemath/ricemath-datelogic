# Methods: week

Source: `src/week.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## WeekOneRule parse

Calculates: a week-one rule from its name. Steps: lower-case the text; `firstweekday` gives `FirstWeekday`; `jan` plus one digit 1 to 7 gives `January(n)`; `dow` plus one digit 1 to 7 gives `Weekday(n)`. Error: `SetUnknownOption` for any other text.

## WeekRules new

Calculates: a week configuration. Steps: the first weekday must fit in `u8` and be 1 to 7; the pair is stored. Error: `SetUnknownOption`.

## WeekRules first_weekday

Calculates: the first weekday. Steps: the stored value. No error.

## WeekRules rule

Calculates: the week-one rule. Steps: the stored value. No error.

## WeekRules with_first_weekday

Calculates: the same rule with another first weekday. Steps: `WeekRules::new(first_weekday, rule)`. Error: `SetUnknownOption`.

## WeekRules week_year_start_number

Calculates: the day number of the first day of week one of a year. Steps: `jan1` = weekday of January 1 (1 to 7); `target` = the January day that the rule selects: `January(n)` gives n; `Weekday(n)` gives 1 + (n - jan1) mod 7; `FirstWeekday` gives 1 + (first - jan1) mod 7; `target_weekday` = (jan1 - 1 + target - 1) mod 7 + 1; the result is the day number of January `target` minus (target_weekday - first) mod 7, which is the first weekday on or before that day. Error: `SetInvalidDate` outside the calendar range.

## WeekRules week_year_start

Calculates: the date of the first day of week one. Steps: `date_of_day_number(week_year_start_number(year))`. Error: as `week_year_start_number`.

## WeekRules weeks_in_year

Calculates: the number of weeks of a week-year. Steps: floor((start of the week-year after - start of this one) / 7). Error: `SetInvalidDate` for a year at the end of the range (year+1 overflow) or outside the calendar.

## WeekRules week_pair

Calculates: the week-year and the week number of a date. Steps: the day number of the date; when it is at or after the start of week one of year+1 the week-year is year+1; when it is before the start of week one of year it is year-1; else year; the week is floor((number - start of week one of the week-year) / 7) + 1. Error: `SetInvalidDate`.

## WeekRules week_in_calendar_year

Calculates: the week number inside the calendar year. Steps: a date at or after the start of week one of year+1 gives 53; a date before the start of week one of the year gives 0; else floor((number - start) / 7) + 1. Error: `SetInvalidDate`.

## WeekRules week_start

Calculates: the first day of a week of a week-year. Steps: the week must be 1 to 53; the date of (start of week one of the week-year + (week - 1) x 7 days). Errors: `SetInvalidArguments` for a week outside 1 to 53; `SetInvalidDate` outside the calendar range.
