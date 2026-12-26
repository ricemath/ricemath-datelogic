# Methods: working

Source: `src/working.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Hours from_context

Calculates: the working hours of the settings. Steps: when `BusinessDayAllHours` is `1` the hours are 0 to 86399; else `BusinessDayStart` and `BusinessDayEnd` are read as `hh:mm` or `hh:mm:ss` (seconds after midnight), with the fallback 09:00 and 17:00 for a setting that cannot be read. Note: the fallback applies only to an unreadable value; the default setting of `Context::new` for the start is 08:00. No error.

## is_working_time

Calculates: whether a time is in the working hours of a working day. Steps: the day is a working day of the calendar and the clock seconds are in start..=end (both inclusive). No error.

## step

Calculates: a move of `days` working days. Steps: fields that do not exist give an error; negative days give `SetInvalidArguments`; with days 0 the result is the first working time at or after the time when `check_time` is true, else the first working day at or after the day (at most `LIMIT` days); with days above 0 the day moves one day at a time in the direction (previous or next) and counts the working days until `days` are counted; a safety limit of LIMIT x min(days, 1000) tries gives `DatesOutOfRange`; with `check_time` the result then moves forward to the first working time. A year outside 1 to 9999 gives `DatesOutOfRange`. Errors: `ParseInvalidDate`, `SetInvalidArguments`, `DatesOutOfRange`.

## nearest

Calculates: the working day nearest to a day, with the same clock. Steps: a working day is returned as it is; else for distance 1 to `LIMIT` the two days at that distance are tried, the later first when `later` is true, else the earlier first; the first working day wins. Errors: `ParseInvalidDate`; `DatesOutOfRange` when none is found.
