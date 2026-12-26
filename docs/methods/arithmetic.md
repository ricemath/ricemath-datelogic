# Methods: arithmetic

Source: `src/arithmetic.rs`. An interval has seven fields `[year, month, week, day, hour, minute,
second]`. An instant is epoch seconds in the years 1 to 9999. `floor` is `div_euclid`.

## add_fields

Calculates: an instant plus seven interval fields `f` (minus them when `subtract`).
Equations. Let `σ = −1` when subtracting, else `1`. Month index `i = 12·year + (month − 1) + σ(12·f0 + f1)`;
`year' = floor(i/12)`, `month' = (i mod 12) + 1`. The day is `min(day, days_in_month(year', month'))`.
The base is `epoch_seconds(year', month', day', h, m, s)`. The rest, in seconds, is
`σ·((7·f2 + f3)·86400 + 3600·f4 + 60·f5 + f6)`, added exactly.
Steps use `i128` so no step overflows. Error: `SetInvalidArguments` when `year'` is outside 1 to 9999
or the total is outside the supported epoch seconds.

## add_interval

Calculates: a standard interval added to, or subtracted from, an instant in UTC. Steps: reject a
business interval (`CalculateUnusableOperand`), then `add_fields` with the fields of the interval.
Same errors as `add_fields`. The month-end rule (keep the day, or the last day of a shorter month) is
the definition of month arithmetic in this library.

## check_size

Calculates: whether an interval is small enough for a date calculation. Definition: for each field
`|f_k| ≤ DATE_LIMITS[k]`; the limits are about 10 000 years in each unit (10 000 years; 120 000 months;
530 000 weeks; 3 660 000 days; 87 840 000 hours; 5 270 400 000 minutes; 316 224 000 000 seconds).
Error: `SetInvalidArguments` on the first field that is larger.

## civil

Calculates: the zone-free text functions `add days`, `add interval`, `add clock`, `combine`,
`difference`. Steps: dates are `YYYY-MM-DD` with an optional ` hh:mm:ss` (hour 0 to 23); an interval
is seven `:`-separated integers; a clock is `h:m:s`. `add days`, `add interval` and `add clock` call
`add_fields` and show the result with a clock part only when the left text had one. `combine` adds or
subtracts two clocks in seconds; `difference` is `right − left` in epoch seconds. Both show signed
`h:m:s` where all parts have the sign of the total and the hours are not limited. Errors:
`SetInvalidArguments` for an unknown function, a wrong form, a day outside the month, or a result
outside the years.

## calcmode-from_name

Calculates: the mode for a lower-case name. Definition: `exact`, `semi`, `approx`, `business`,
`bsemi`, `bapprox` map to the six modes; every other text, including upper case, gives `None`.

## wall_of

Calculates: the wall-clock time of an instant in a zone, as seconds counted as if the wall clock were
UTC. Equation: `wall = t + utoff`, where `utoff` is the UTC offset in seconds of the zone period that
contains `t`. The period comes from the IANA data of the repository. Errors: `ParseUnknownZone` for an
unknown zone, `DatesOutOfRange` outside the data.

## add_business

Calculates: a business interval added to an instant in UTC, no holidays. Steps in the code:
1. `len` is the working seconds of a day; `per_week` is the working days of a week (Monday first).
   Reject a standard interval or a `day_start` outside 0 to 86399.
2. Position of the instant on the line of working time: with `days = floor(t/86400)`,
   `week = floor((days − 4)/7)`, `wd = (days − 4) mod 7` (1970-01-01 is a Thursday), the position is
   `(week·per_week + min(wd, per_week))·len`, plus `clamp(time − day_start, 0, len)` when `wd < per_week`.
3. Add or subtract the length of the interval in working seconds.
4. Back: `index = floor(p/len)`, `offset = p mod len`, day `4 + 7·floor(index/per_week) + (index mod per_week)`,
   seconds `day·86400 + day_start + offset`.
Error: `CalculateUnusableOperand`; `SetInvalidArguments` when the result does not fit.
Gap: the rules for a time outside working time come from the scenarios; there is no published source.

## difference

Calculates: the interval from `from` to `to` in a mode. Steps: for the three approximate modes, count
`months = (12·y2 + m2) − (12·y1 + m1)` and move `from` by those months with `add_fields`; then the
rest `seconds` is `to − start` in elapsed seconds, or in working seconds (position difference of
`add_business`) for the business modes. Then: exact: all in hours, minutes, seconds; business: days of
`day_seconds` plus a clock; semi: weeks (`days / per_week`), days and a clock; approx: years
`months/12`, months `months mod 12`, then as semi. Truncating division gives every part the sign of
the direction. Error: `SetInvalidArguments` when a part does not fit in `i64`.
Gap: the modes are defined by the scenarios; there is no published source.

## range_interrupts

Calculates: whether a result outside the years 1 to 9999 is an interruption (no answer) and not a normal
rejection. Steps: the total in seconds with the weights year 31 556 952 (365.2425 days), month
2 629 746 (one twelfth), week 604 800, day 86 400, hour 3 600, minute 60, second 1. If the movement is
upward (`total ≥ 0` and adding, or `total < 0` and subtracting) the answer is true when a year, month,
week or day field is not 0; otherwise when a year, month or week field is not 0. The split is set by the
scenarios. Gap: no published source.

## invert_interval

Calculates: the date `x` such that `add_interval(x, interval) = date`, if there is one.
Steps: take away the weeks, days and the clock part first (`add_fields` with subtract); then the years
and months; add the interval again to the candidate; give the candidate when it equals `date`, else
`CalculateUnusableOperand` (month-end clamping can make a date unreachable). Business interval:
`CalculateUnusableOperand`. Range error: `SetInvalidArguments`. Gap: the order of the steps comes from
the scenarios.

## invert_business

Calculates: the date that gives `date` when a business interval with years or months is added.
Steps: take away weeks, days and clock in working time; take away years and months in the calendar;
if moving that candidate into working time changes it, the candidates are the moved time and the start
of the work day of the last working weekday at or before it; else the candidate itself. Each candidate
is checked by adding the interval forward; the first one that gives the same calendar day as `date` is
the answer. Else `CalculateUnusableOperand`. Gap: set by the scenarios.

## instant_of_wall

Calculates: the instant of a wall-clock time in a zone. Steps: ask the zone data for the period that
contains the wall time (later period for a time shown twice); `t = wall − utoff`. A time that the zone
skips: with `strict` an error `CalculateUnusableOperand`; else take the offset of the period one day
before (`later`) or one day after, and `t = wall − utoff`. Gap: the rule for skipped times is set by the
scenarios and has no published source.

## instant_of_wall_preferring

Calculates: as `instant_of_wall`, with a choice for a wall time that the zone shows twice. Steps: ask
the zone data for the period that contains the wall time; when `prefer_dst` is true, take the daylight
period (the earlier one at the usual end of summer time), else the later period; then `t = wall − utoff`.
A skipped time follows `instant_of_wall`. Gap: the choice is set by the scenarios and has no published
source.

## add_interval_in_zone_preferring

Calculates: as `add_interval_in_zone`, with the same choice for a result wall time that the zone shows
twice. Steps: the calendar fields move the wall clock; the wall time converts with
`instant_of_wall_preferring`, and `prefer_dst` applies only when the movement is forward; then hours,
minutes and seconds are added as elapsed seconds with checked arithmetic. Gap: no published source.

## add_interval_in_zone

Calculates: a standard interval added to an instant in a zone. Steps: years, months, weeks and days
move the wall clock (`wall_of`, `add_fields` on those fields, `instant_of_wall` with the direction of
the movement for skipped times); then hours, minutes and seconds are added as elapsed seconds with
checked arithmetic. A business interval is `CalculateUnusableOperand`. Gap: no published source.

## invert_interval_in_zone

Calculates: the instant that gives `date` when a standard interval is added in the zone. Steps: take
away the elapsed part, move to wall time, take away weeks and days, then years and months, convert with
`instant_of_wall` in strict mode, and check by adding the interval again; a mismatch or a skipped wall
time gives `CalculateUnusableOperand`. Gap: no published source.

## difference_with

Calculates: the same interval as `difference`, with an optional counter of working seconds. Steps:
call `difference` in the same way; when the mode is a business mode and a counter is given, the
working seconds between the start and the end come from the counter, not from the schedule. Without a
counter the result is the result of `difference`. Errors: those of `difference` and those of the
counter. The function is a definition: it only chooses where the count of working seconds comes from.
