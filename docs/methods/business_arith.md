# Methods: business_arith

Source: `src/business_arith.rs`. Business arithmetic with a holiday calendar. `hs` and `he` are the
start and the end of the working day in seconds after midnight (`Calendar::hours`).

## add_business_in

Calculates: a business interval added to a wall-clock date, or subtracted. Steps:
1. Reject a standard interval or `day_start` outside 0 to 86399 (`CalculateUnusableOperand`).
2. Years and months (`f0`, `f1`) move first with `add_fields`.
3. The rest (weeks, days, clock) is a length in working seconds. With no usable holiday the function
   uses `add_business`; otherwise it walks: adding moves a time before `hs` to `hs`, a time after `he` to
   the next working day at `hs`, and a non-working day to the next working day at `hs`; then each day
   gives `he − time` seconds; the walk stops in the day where the rest is smaller than what is left of
   the day. Subtracting is the mirror (the walk goes back and uses `time − hs`).
4. At most `LIMIT_DAYS` days are walked; then `SetInvalidArguments`.
Errors: `CalculateUnusableOperand`, `SetInvalidArguments`. Gap: the behaviour outside working time is
set by the scenarios; there is no published source.

## invert_business_in

Calculates: the date that gives `date` when the business interval is added. Steps: the date must be a
working moment (else `CalculateUnusableOperand`); take the rest away in working time; take years and
months away in the calendar; when there are months and the candidate is not in working time, also try the
start of the earlier working day; check each candidate by adding the interval again; it is the answer
when the day is the same as `date` or the position on the working-time line is the same (the end of a work
day is the start of the next). Else `CalculateUnusableOperand`. Gap: set by the scenarios.

## working_seconds

Calculates: the working seconds from `from` to `to` in a calendar with holidays. Steps: when `from`
is after `to`, swap the two and negate the result; for each calendar day from the day of `from` to the
day of `to` that is a working day, take the part of that day that lies inside the working hours and
inside `[from, to]` (the first day starts at the time of `from`, the last day ends at the time of `to`),
and add up the parts. Errors: `SetInvalidArguments` when the two instants are more than the day limit
apart. The function is a definition: a sum of overlaps of two intervals.

The search for ONE working day (`next_working`, and the search for an earlier working day in `invert_business_in`) stops with `SetInvalidArguments` when it finds no working day in `NO_WORKING_YEARS` (30) years in sequence (30 times 366 days). A long walk over many working days keeps the limit of 400000 steps.

## search_working

Calculates: the search for one working day from a start day, and the number of days that the search asked. Steps: ask each day in the given direction; stop at the first working day; stop with `SetInvalidArguments` after `NO_WORKING_YEARS` (30) years in sequence with no working day. The function is an algorithm set by the scenarios.
