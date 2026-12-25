# Methods: calendar

Source: `src/calendar.rs`. The calendar is the proleptic Gregorian calendar. A day number counts
days; day 1 is 0001-01-01. Year numbers are `i64`; functions return a typed error for a value outside
their range and never panic. `floor` means rounding toward minus infinity (`div_euclid`).

## is_leap_year

Calculates: whether a year has 366 days.

Definition: `year` is a leap year when `4 | year` and (`100 ∤ year` or `400 | year`). The code uses
`rem_euclid`, so year 0 and negative years follow the same rule. No range check, no error.

## days_in_year

Calculates: 365 or 366. Equation: `days = 366` if `is_leap_year(year)`, else `365` (days).
Steps: one call of `is_leap_year`. No error.

## days_in_month

Calculates: the days of a month. Definition: months 1, 3, 5, 7, 8, 10, 12 have 31 days; 4, 6, 9, 11
have 30; month 2 has 29 in a leap year and 28 otherwise. Steps: one `match` on the month.
Error: `SetInvalidArguments` when the month is not 1 to 12. The year is not checked.

## days_in_all_months

Calculates: the twelve month lengths, January first. Definition: the array
`[31,28,31,30,31,30,31,31,30,31,30,31]`; element 2 is 29 in a leap year. No error.

## expand_short_year

Calculates: the year for a two-digit text `t` (0 to 99) and a current year `c`.
Equation: `s = c - 89` (89 is `SHORT_YEAR_WINDOW`); `year = s + ((t - s) mod 100)`, with a result of
`mod` in 0 to 99. So the window is `s` to `s + 99` and holds exactly one year with last two digits `t`.
Errors: `SetInvalidArguments` when `t` is not 0 to 99 or `|c|` is more than 10^9. The window length 89
is a decision of the specification.

## day_number

Calculates: the day number `n` of a valid date (day 1 is 0001-01-01), in days.

Derivation (era method). Start from these facts: the Gregorian rule has 97 leap days in 400 years, so
an era of 400 years has `146097 = 400·365 + 97` days; a year that starts on March 1 has its leap day
last, so the leap days before a year are a function of the year alone.
1. Let `y = year − 1` when `month ≤ 2`, else `y = year` (the year of the March-year). Let
   `e = floor(y / 400)` and `yoe = y − 400·e`, so `0 ≤ yoe ≤ 399`.
2. Let `mp = (month + 9) mod 12` (March is 0, February is 11). The days from March 1 to the first of
   month `mp` are `floor((153·mp + 2) / 5)`: five months from March have 31+30+31+30+31 = 153 days, and
   the term gives 0, 31, 61, 92, 122, 153, 184, 214, 245, 275, 306, 337. So the day of the March-year
   is `doy = floor((153·mp + 2)/5) + day − 1`.
3. The days from March 1 of year-of-era 0 are `doe = 365·yoe + floor(yoe/4) − floor(yoe/100) + doy`.
   The term `floor(yoe/4) − floor(yoe/100)` counts the leap days of the complete years before; the
   400-year term is zero because `yoe < 400`.
4. The days from 0000-03-01 are `146097·e + doe`. From 0000-03-01 to 0001-01-01 are 306 days
   (March to December of year 0 have 31+30+31+30+31+31+30+31+30+31), and 0001-01-01 is day 1, so
   `n = 146097·e + doe − 305`.

Range: the date must exist (`SetInvalidDate`) and `|year| ≤ 10^9`.

## date_of_day_number

Calculates: the date of a day number. Steps (the code): `z = n + 305`; `e = floor(z/146097)`;
`doe = z − 146097·e`; `yoe = floor((doe − floor(doe/1460) + floor(doe/36524) − floor(doe/146096))/365)`;
`doy = doe − (365·yoe + floor(yoe/4) − floor(yoe/100))`; `mp = floor((5·doy + 2)/153)`;
`day = doy − floor((153·mp + 2)/5) + 1`; `month = mp + 3` if `mp < 10`, else `mp − 9`;
`year = yoe + 400·e + 1` if `month ≤ 2`, else `yoe + 400·e`.
This inverts `day_number`. Range: `|n| ≤ 366·10^9`, else `SetInvalidArguments`.
Gap: the step for `yoe` removes leap days from `doe` before the division by 365; its proof is not
written in this section yet, so the function is in the gap list.

## weekday

Calculates: the weekday, 1 = Monday to 7 = Sunday.
Equation: `w = ((n − 1) mod 7) + 1`, with `n` from `day_number`; 0001-01-01 is a Monday (starting
fact of the specification). For year 1 and later this is the proleptic Gregorian weekday.
For year 0 and earlier the scenarios show a result one weekday later than the proleptic one for years
0 and −1; the code adds a shift `s = (b/4 − floor(b/4)) − (b/100 − floor(b/100)) + (b/400 − floor(b/400))`
with `b = year − 1` and `/` rounding toward zero. This shift is fitted to two scenario years, so it
is not derived. Error: `SetInvalidDate` for a date that does not exist.

## epoch_seconds

Calculates: the Unix seconds of a UTC civil time, in seconds.
Equation: `t = (n − 719163)·86400 + 3600·h + 60·m + s`. The constant 719163 is the day number of
1970-01-01: from 0001-01-01 to 1970-01-01 are `1969·365 + (492 − 19 + 4) = 719162` days, the leap
days being `floor(1968/4) − floor(1968/100) + floor(1968/400)`; day 1 is the first day, so the number
is 719163.
Steps: check the year is 1 to 9999; `n = day_number`; check the clock (hour 24 only with minute and
second 0); compute `t`; reject `t > 253402300799`.
Errors: `SetInvalidDate` for year or date, `SetInvalidTimeArgument` for the clock. Bounds:
`MIN_EPOCH_SECONDS = (1 − 719163)·86400 = −62135596800`; `MAX_EPOCH_SECONDS = 253402300799` is
9999-12-31 23:59:59.

## civil_from_epoch

Calculates: `[year, month, day, hour, minute, second]` of epoch seconds `t`.
Steps: reject `t` outside `MIN_EPOCH_SECONDS..=MAX_EPOCH_SECONDS` (`SetInvalidArguments`);
`days = floor(t/86400)`, `rest = t − 86400·days`; the date is `date_of_day_number(days + 719163)`; the
clock is `rest/3600`, `rest mod 3600 / 60`, `rest mod 60`. This is the inverse of `epoch_seconds`
for a clock below 24 and depends on `date_of_day_number`.

## is_valid_date_time

Calculates: whether six fields are a valid UTC date and time. Definition: year 1 to 9999, month 1 to
12, day 1 to the month length, and `is_valid_clock`. No error; the answer is a boolean.

## is_valid_clock

Calculates: whether `hour:minute:second` is a time of day. Definition: hour 0 to 23, minute 0 to 59,
second 0 to 59; or exactly `24:00:00`. No error.

## day_of_year

Calculates: the ordinal of a date in its year, 1 to 366.
Equation: `d = n(year, month, day) − n(year, 1, 1) + 1`, both with `day_number`. Error:
`SetInvalidDate` for a date that does not exist.

## date_of_ordinal

Calculates: month and day of ordinal `k` in `year`.
Definition: the month is the first one for which `k` is not more than the sum of the month lengths so
far; the day is `k` less the lengths of the earlier months. Steps: walk the 12 lengths of
`days_in_all_months`. Errors: `SetInvalidArguments` for `k < 1`, `k` above the days of the year, or
`|year| > 10^9`.

## nth_weekday

Calculates: the date of the `n`th weekday `w` of a month, or of the year when no month is given;
negative `n` counts from the end.
Equations. Let `L` be the length of the period in days and `w1` the weekday of its first day. The
offset of the first such day is `f = (w − w1) mod 7`. For `n > 0` the offset is `f + 7(n − 1)`. For
`n < 0` the last such day has offset `l = f + 7·floor((L − 1 − f)/7)` and the offset is `l + 7(n + 1)`.
The result is `None` when the offset is below 0 or not below `L`, or `|n| > 53`. A month result is
day `offset + 1`; a year result goes through `date_of_ordinal`.
Errors: `SetInvalidArguments` for year outside 1 to 9999, `n = 0`, weekday outside 1 to 7, month outside 1
to 12.
