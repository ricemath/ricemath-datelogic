# Differences and open decisions

The scenarios in `spec/features/` come from observations of the behaviour of an existing system.
Some of that behaviour is a defect. This file lists each scenario where the expected result is not
the observed result. It also lists the scenarios where the observed result is unusual and nobody
has decided yet if it is correct.

- "Observed" is the behaviour of the observed system.
- "Expected" is the result in the scenario now. An implementation must give this result.

## 1. Changed expectations

193 cases have a new expected result.

| Class | Cases |
| --- | --- |
| Invalid arguments are rejected | 121 |
| Impossible dates are rejected | 30 |
| One form of a valid value was refused | 1 |
| The two instants of a repeated hour are different | 2 |
| A local time that does not exist is rejected | 1 |
| A failure must report a failure | 5 |
| Text of a pattern is kept | 1 |
| Short years have leading zeros | 3 |
| A rejected pattern has no effect on the next pattern | 1 |
| A correct weekday is accepted | 2 |
| Fixed zones have the sign of the IANA database | 3 |
| A reading follows the last parse | 14 |
| An argument of the wrong type gives an error | 9 |
| **Total** | **193** |

### 1.1 Invalid arguments are rejected

A value outside its range, a text that is not a number, or a missing or absent argument gave a result. Now the request is rejected.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `calendar-lengths/unusual-arguments` | CL-CAL-M0-2039-SCALAR | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-M0-2040-SCALAR | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-OMITTED | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-ABSENT | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-TEXT | number 32 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-NEGATIVE | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-HIGH | number 30 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-YEAR-OMITTED | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-YEAR-ABSENT | number 29 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-M-YEAR-TEXT | number 29 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-Y-OMITTED | number 366 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-Y-ABSENT | number 366 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-CAL-INVALID-Y-TEXT | number 366 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-M0-2039-SCALAR | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-M0-2040-SCALAR | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-OMITTED | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-ABSENT | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-TEXT | number 32 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-NEGATIVE | number 31 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-HIGH | number 30 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-YEAR-OMITTED | number 29 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-YEAR-ABSENT | number 29 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-M-YEAR-TEXT | number 29 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-Y-OMITTED | number 366 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-Y-ABSENT | number 366 | the request is rejected |
| `calendar-lengths/unusual-arguments` | CL-TEXT-INVALID-Y-TEXT | number 366 | the request is rejected |
| `calendar/calendar-positions` | A zero weekday occurrence is rejected | 2040-04-03 | the request is rejected |
| `date-set/individual-fields` | DSET-FIELD-016-NONNUMERIC | accepted: 2040-02-nope 16:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-017-ABSENT | accepted: 2040-02-absent 16:05:09 | status 1 with an error and no value |
| `day-ordinal/invalid-day` | DO-TEXT-ZERO | text "31st" | the request is rejected |
| `day-ordinal/invalid-day` | DO-TEXT-NEGATIVE | text "30th" | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-OMITTED-BASE | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-OMITTED-TEXT | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-ABSENT-BASE | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-ABSENT-TEXT | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-EMPTY-BASE | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-EMPTY-TEXT | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-SPACE-BASE | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-SPACE-TEXT | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-NONNUMERIC4-BASE | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-NONNUMERIC4-TEXT | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-NONNUMERIC3-BASE | numeric flag 1 | the request is rejected |
| `leap-years/invalid-and-outside` | LY-EDGE-NONNUMERIC3-TEXT | numeric flag 1 | the request is rejected |
| `nth-weekdays/edge-occurrences` | NEGATIVE-ZERO | [2040, 4, 3] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-OCCURRENCE-ZERO | [2041, 5, 1] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-WEEKDAY-ZERO | [2041, 5, 5] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-WEEKDAY-EIGHT | [2041, 5, 6] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-MONTH-13 | [2041, 13, 7] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-ALL-OMITTED | [0, 1, 1] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-ALL-ABSENT | [0, 1, 1] | the request is rejected |
| `nth-weekdays/invalid-inputs` | NWD-P5-ALL-NONNUMERIC | [0, 1, 1] | the request is rejected |
| `week-count-edges/unusual-years` | WCE-OMITTED | 52 | the request is rejected |
| `week-count-edges/unusual-years` | WCE-ABSENT | 52 | the request is rejected |
| `week-count-edges/unusual-years` | WCE-EMPTY | 52 | the request is rejected |
| `week-count-edges/unusual-years` | WCE-TEXT | 52 | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-WEEK-0 | [2040,1,2] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-WEEK-NEG1 | [2040,1,2] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-WEEK-54 | [2041,1,7] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-WEEK-ABSENT | [2040,1,2] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-WEEK-TEXT | [2040,1,2] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-YEAR-ABSENT | [null,1,2] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-INVERSE-YEAR-TEXT | ["year",1,2] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-EMPTY | [null,52] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-YEAR | [2040,52] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-YEAR-MONTH | [2039,52] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-MONTH-0 | [2041,1] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-MONTH-13 | [2041,1] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-DAY-0 | [2039,52] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-DAY-32 | [2040,5] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-FEB-30 | [2040,9] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-TEXT-YEAR | [-1,52] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-TEXT-MONTH | [2041,1] | the request is rejected |
| `week-rules-edges/calendar-requests` | WRE-CAL-FORWARD-DATE-TEXT-DAY | [2039,52] | the request is rejected |
| `week-year-starts/unusual-years` | WYS-OMITTED | {"year":{},"month":1,"day":2} | the request is rejected |
| `week-year-starts/unusual-years` | WYS-ABSENT | {"year":{},"month":1,"day":2} | the request is rejected |
| `week-year-starts/unusual-years` | WYS-EMPTY | {"year":{"value":""},"month":1,"day":2} | the request is rejected |
| `week-year-starts/unusual-years` | WYS-TEXT | {"year":{"value":"year"},"month":1,"day":2} | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-MONTH-ZERO | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-MONTH-13 | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-MONTH-NEG1 | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-DAY-ZERO | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-DAY-NEG1 | weekday 5 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-DAY-32 | weekday 3 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-COMMON-FEB29 | weekday 5 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-LEAP-FEB30 | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-APRIL31 | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-YEAR-EMPTY | weekday 7 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-MONTH-EMPTY | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-DAY-EMPTY | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-YEAR-NONNUMERIC | weekday 7 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-MONTH-NONNUMERIC | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-DAY-NONNUMERIC | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-YEAR-ABSENT | weekday 7 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-MONTH-ABSENT | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-CAL-DAY-ABSENT | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-MONTH-ZERO | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-MONTH-13 | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-MONTH-NEG1 | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-DAY-ZERO | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-DAY-NEG1 | weekday 5 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-DAY-32 | weekday 3 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-COMMON-FEB29 | weekday 5 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-LEAP-FEB30 | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-APRIL31 | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-YEAR-EMPTY | weekday 7 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-MONTH-EMPTY | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-DAY-EMPTY | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-YEAR-NONNUMERIC | weekday 7 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-MONTH-NONNUMERIC | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-DAY-NONNUMERIC | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-YEAR-ABSENT | weekday 7 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-MONTH-ABSENT | weekday 4 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-FIELD-TEXT-DAY-ABSENT | weekday 6 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-MISSING-CAL-ALL | weekday 3 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-MISSING-CAL-AFTER-FIRST | weekday 3 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-MISSING-CAL-AFTER-SECOND | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-MISSING-TEXT-ALL | weekday 3 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-MISSING-TEXT-AFTER-FIRST | weekday 2 | the request is rejected |
| `weekdays/invalid-and-short-years` | WD-P3-MISSING-TEXT-AFTER-SECOND | weekday 3 | the request is rejected |
| `zones-business/holiday-lists` | A fractional year | a list with a date that does not exist | the request is rejected |
| `zones-business/holiday-lists` | A text year | a list with a date that does not exist | the request is rejected |

### 1.2 Impossible dates are rejected

The result, or the stored value, was a date that does not exist, such as month 13 or day 0. Now the request is rejected.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `date-set/edge-cases` | DSE-MONTH-NEGATIVE | accepted: 2040--1-29 16:05:09 | status 1 with an error and no value |
| `date-set/edge-cases` | DSE-MINUTE-NEGATIVE | accepted: 2040-02-29 16:-1:09 | status 1 with an error and no value |
| `date-set/edge-cases` | DSE-SECOND-NEGATIVE | accepted: 2040-02-29 16:05:-30 | status 1 with an error and no value |
| `date-set/edge-cases` | DSE-DEFAULTED-DATE-YEAR | accepted: 0001-02-29 00:00:00 | status 1 with an error and no value |
| `date-set/edge-cases` | one-call replacement of "m" with 13 | 2040132916:05:09 | the request is rejected |
| `date-set/edge-cases` | one-call replacement of "d" with 31 | 2040023116:05:09 | the request is rejected |
| `date-set/individual-fields` | DSET-FIELD-008-MONTH-ZERO | accepted: 2040-00-29 16:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-009-DAY-ZERO | accepted: 2040-02-00 16:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-010-MONTH-13 | accepted: 2040-13-29 16:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-011-DAY-31-WIDE | accepted: 2040-02-31 16:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-012-DAY-32 | accepted: 2040-02-32 16:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-013-HOUR-24 | accepted: 2040-02-29 24:05:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-014-MINUTE-60 | accepted: 2040-02-29 16:60:09 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-015-SECOND-60 | accepted: 2040-02-29 16:05:60 | status 1 with an error and no value |
| `date-set/individual-fields` | DSET-FIELD-034-NEGATIVE-DAY | accepted: 2040-02--1 16:05:09 | status 1 with an error and no value |
| `epoch/epoch-edges` | AFTER-LAST-YEAR | [10000, 1, 1, 0, 0, 0] | the request is rejected |
| `epoch/epoch-edges` | BEFORE-FIRST-YEAR | [1, 1, 1, 0, 0, -1] | the request is rejected |
| `value-lifecycle/value-state-and-errors` | VAL-014 Replacing only the day with 31 in February is rejected | status 0 and the value 2040-02-31 16:05:09 | status 1 with an error and no value |
| `value-serialization/unusual-requests` | VS-DATE-JOIN-UNCHECKED-FIELDS | text "2040134025:61:0x" | the request is rejected |
| `year-day-conversions/unusual-inputs` | A leap day in a common year is rejected | 60 | the request is rejected |
| `year-day-conversions/unusual-inputs` | YDC-EDGE-CAL-COMMON-366 | [2039,13,1] | the request is rejected |
| `year-day-conversions/unusual-inputs` | YDC-EDGE-CAL-LEAP-367 | [2040,13,1] | the request is rejected |
| `year-day-conversions/unusual-inputs` | YDC-EDGE-CAL-ZERO | [2040,1,0] | the request is rejected |
| `year-day-conversions/unusual-inputs` | YDC-EDGE-CAL-NEGATIVE | [2040,1,-1] | the request is rejected |
| `year-day-conversions/unusual-inputs` | YDC-EDGE-TEXT-COMMON-366 | [2039,13,1,0,0,0] | the request is rejected |
| `year-day-conversions/edges` | OVERFLOW-CAL | [2100, 13, 1] | the request is rejected |
| `year-day-conversions/edges` | OVERFLOW-TEXT | [2100, 13, 1, 0, 0, 0] | the request is rejected |
| `year-day-conversions/edges` | HALF-CAL | [2040, 1, 0, 12, 0, 0] | the request is rejected |
| `year-day-conversions/edges` | HALF-TEXT | [2040, 1, 0, 12, 0, 0] | the request is rejected |
| `year-day-conversions/edges` | MINUS-HALF-CAL | [2040, 1, 0, -12, 0, 0] | the request is rejected |

### 1.3 One form of a valid value was refused

Now all written forms of the same value have the same result.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `calendar-checks/edge-validation` | END-OF-DAY-ZERO-TEXT | 0 | 1 |

### 1.4 The two instants of a repeated hour are different

A local time that occurs two times was read as one instant. Now the daylight-saving instant is before the standard instant.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `date-comparison/edge-cases` | Two instants in one repeated local hour are ordered | 0 (equal) | -1 (before) |
| `zone-names/date-settings` | Daylight flag chooses the overlap occurrence (flags dst, dstonly) | CST -0600 | CDT -0500 |

### 1.5 A local time that does not exist is rejected

A pattern accepted a local time in the hour that the zone skips.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `scripted-cases/parsing-formats` | SCR-FMT-014 a local time that the zone skips | accepted as 2041-03-10 02:30:00 | the request is rejected (pattern/invalid-in-zone) |

### 1.6 A failure must report a failure

The operation reported success, but the value was lost and an error was stored. Now the operation reports a failure.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `navigation/value-edges` | NEXT-HOUR-25 | success, but the value is lost | the request fails with status 1 and an error |
| `navigation/value-edges` | PREV-HOUR-25 | success, but the value is lost | the request fails with status 1 and an error |
| `navigation/value-edges` | NEXT-PAST-LAST-YEAR | success, but the value is lost | the request fails with status 1 and an error |
| `navigation/value-navigation` | NAV-VALUE-NEXT-DST-GAP | success, but the value is lost | the request fails with status 1 and an error |
| `navigation/value-navigation` | NAV-VALUE-PREV-DST-GAP | success, but the value is lost | the request fails with status 1 and an error |

### 1.7 Text of a pattern is kept

A pattern lost its last character when that character was a zero.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `rendering/date-directive-edges` | A trailing zero character is kept | "", "2040", "16" | "0", "20400", "160" |

### 1.8 Short years have leading zeros

Years below 1000 gave a blank or the wrong two digits. Now the digits are those of the four-digit year.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `rendering/date-directive-edges` | A three-digit year in POSIX mode | %C "99", %g "0g" | %C "09", %g "99" |
| `rendering/date-directive-edges` | The first supported year | %y " 1" | %y "01" |
| `rendering/week-numbering` | Week numbering on 0001-01-02 in POSIX mode | %g "0g" | %g "01" |

### 1.9 A rejected pattern has no effect on the next pattern

The next correct pattern on the same value was also rejected.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `pattern-parsing/edges` | A rejected pattern does not affect a later pattern on the same value | rejected as year-twice | 2040-02-29 00:00:00 |

### 1.10 A correct weekday is accepted

A date with an ISO week and its correct weekday was rejected.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `scripted-cases/parsing-formats` | SCR-FMT-005 ISO week year with week and a later weekday name | rejected, wrong weekday | accepted |
| `scripted-cases/parsing-formats` | SCR-FMT-006 ISO week year with week and weekday number | rejected, wrong weekday | accepted |

### 1.11 Fixed zones have the sign of the IANA database

`Etc/GMT+5` was five hours ahead of UTC. In the IANA database it is five hours behind UTC.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `fixed-offsets/edges` | FO-ETC-NAME | 2040022907:34:56; 2040-02-29 12:34:56 +0500 GMT+5; +05:00:00 | 2040022917:34:56; 2040-02-29 12:34:56 -0500 -05; -05:00:00 |
| `zone-periods/fixed-zone-sign` | ZP-ALL-FIXED | 0001-01-02 00:00:00 UTC through 9999-12-31 00:00:00 UTC, +05:00:00, GMT+5, dst 0 | 0001-01-02 00:00:00 UTC through 9999-12-31 00:00:00 UTC, -05:00:00, -05, dst 0 |
| `zone-periods/fixed-zone-sign` | ZP-DATE-WALL-FIXED | 0001-01-02 00:00:00 UTC through 9999-12-31 00:00:00 UTC, +05:00:00, GMT+5, dst 0 | 0001-01-02 00:00:00 UTC through 9999-12-31 00:00:00 UTC, -05:00:00, -05, dst 0 |

### 1.12 A reading follows the last parse

A reading in another zone gave the value from before a date-only or time-only parse.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `parse-cache/partial-parse-reset` | PC-DATE-PRE-LOCAL-SCALAR | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-02-29 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-DATE-PRE-GMT-SCALAR | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-02-29 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-PRE-LOCAL-SCALAR | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-PRE-GMT-SCALAR | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-DATE-PRE-LOCAL-LIST | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-02-29 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-DATE-PRE-GMT-LIST | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-02-29 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-PRE-LOCAL-LIST | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-PRE-GMT-LIST | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-DATE-PRE-BOTH | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-02-29 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-PRE-BOTH | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-DATE-FAIL-CLEAR-THEN-SUCCESS | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-03-01 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-FAIL-CLEAR-THEN-SUCCESS | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-DATE-RECOVER-WITH-PARSE | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2040-02-29 07:08:09 Etc/UTC |
| `parse-cache/partial-parse-reset` | PC-TIME-RECOVER-WITH-PARSE | 2039-12-31 12:08:09 Etc/UTC (value before the change) | 2039-12-31 16:05:09 Etc/UTC |

### 1.13 An argument of the wrong type gives an error

The operation gave no answer. Now it gives status 1, an error, and no value.

| Feature | Case | Observed | Expected |
| --- | --- | --- | --- |
| `date-set/date-and-time` | DSET-DATE-011-SCALAR | no answer | status 1 with an error and no value |
| `date-set/date-and-time` | DSET-TIME-011-SCALAR | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZONE-003-OFFSET-TEXT | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZONE-004-OFFSET-LIST | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZONE-009-INVALID-ZONE | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZONE-020-TWO-AS-SINGLE-ARG | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZDATE-003-OFFSET-LIST | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZDATE-010-INVALID-ZONE | no answer | status 1 with an error and no value |
| `date-set/zone-and-zoned-date` | DSET-ZDATE-015-OFFSET-TEXT | no answer | status 1 with an error and no value |

## 2. Rejections that were interruptions

In these cases the observed system stopped with an internal failure and gave no answer. The
scenario now expects a normal rejection of the request. These cases are not in the table of
section 1, because the request has no result before and after the change.

| Feature | Cases | Request |
| --- | --- | --- |
| `arithmetic/arithmetic-calculation-modes` | ARITH-RANGE-PAST-DAY, ARITH-RANGE-PAST-HOUR, ARITH-RANGE-PAST-WEEK | a calculation with a result outside years 0001 to 9999 |
| `recurrence/frequency-grammar` | RECUR-MAX-ATTEMPTS-REJECTED | a search that passes the attempt limit |
| `recurrence/retrieval` | RECUR-NTH-CALENDAR-END | an event after year 9999 |
| `replace-time/edge-cases` | RTE-CUR-ONE-DIGIT-MINUTE, RTE-CUR-EMPTY-TIME | a time text that is not a time |
| `value-serialization/edge-cases` | VSR-UTC-AFTER-LAST, VSR-UTC-BEFORE-FIRST | a UTC reading outside years 0001 to 9999 |
| `pattern-parsing/explicit-patterns` | PTN-59 | a pattern that is not a valid regular expression |
| `parse-cache/full-parse-reset` | PC-PARSE-FAIL-LOCAL-READ, PC-PARSE-FAIL-GMT-READ | a reading in another zone after a failed parse whose error is cleared |
| `arithmetic/arithmetic-dst-business-edges` | the moves of a date that is not readable | a business-day move without a date |
| `week-rules-edges/calendar-requests` | the requests without a civil date or without a week | an incomplete week request |
| `config-files/loading`, `config-files/text-loading` | the files with the line `not an assignment` | a configuration line without an equals sign |

Messages for people are not part of the specification. Where the observed system wrote a message
only, the scenario has no expectation for it. Where the message has a meaning, the scenario
expects a diagnostic code (`spec/PROTOCOL.md`, section 4.7).

## 3. Undecided behaviour

An implementation must give the results that are in the scenarios. If you think that a result is
wrong, do not change the scenario. Report it.

### 3.1 Questions

1. Calendar functions accept year 0, negative years and year 10000. Must they reject them?
2. Some calendar functions accept a year, a month or a day with a fraction.
3. Month 0 in a request for the Nth weekday is the same as "no month".
4. The first day of week 53 of a year with 52 weeks is the first day of the next week-year. All
   higher week numbers are rejected.
5. An invalid first weekday in a week-number request has no error.
6. The leap-year and length functions use the year text `00` as year 0, also when a short-year
   setting selects a different century, for example 2100.
7. An uppercase mode name in a calculation is accepted, but the difference is empty
   (ARITH-UPPERCASE-MODE).
8. A yearly recurrence with February 29 as its anchor has an event on February 28 after the
   anchor, but no event in the year before the anchor (RECUR-LEAP-INTERVAL).
9. Arguments of a recurrence are found by position. An absent modifier argument moves the others.
10. An anchor that is not readable is accepted. The error occurs only when events are read.
11. After a listing without events, `following` and `preceding` give no event (SCR-REC-012).
    Decided in DL-68.
12. After a change of the modifiers, a second listing of fixed dates uses the new modifiers
    (SCR-REC-017). Decided in DL-68.
13. A recurrence with an interval of zero in all fields has no end. No scenario has this case.
    Reject it.
14. The week date `-9-W02-3` is rejected with `parse/unrecognized` (SCR-PAR-049); a one-digit year must be the digit of the current year. Decided in DL-68.
15. Some phrases of the languages give surprising results. For example, the Russian phrases for "3
    days later" have the time 15:00, because a part of the word is also read as a time.
16. The text `next week Sunday` gives the Sunday of next week when weeks start on Sunday, with the
    time of day kept (SCR-PAR-044). Decided in DL-68.
17. A time of 24:00:00 stays in a value as hour 24. It is the same instant as 00:00:00 of the next
    day.
18. Partial parsing uses one letter as a zone (`x 2040-02-29`), and it accepts a list that has a
    number as a token.
19. Date-only parsing has no effect from the options `skip-duration` and `skip-holidays`.
20. Patterns have no anchors. Text before and after the match is ignored.
21. In a pattern, an ISO week that occurs two times has the code `month-twice`.
22. A pattern with a Sunday week and a weekday number is rejected (PTN-30, PTN-31). A pattern with
    epoch seconds accepts text after the number (PTN-64, PTN-65), and rejects a zone name
    (SCR-FMT-013).
23. Zone discovery from an offset never finds a zone. Discovery stops at a `cmdfield` method whose
    field does not exist.
24. An offset of -14:00 selects a zone with the name `GMT-14`.
25. Zone data starts at 0001-01-02 and ends at 9999-12-31. Instants outside this range have no
    zone period.
26. A move to the previous weekday that ends in the first days of year 1 gives an empty text
    (PREV-INTO-FIRST-YEAR-DAY-TEXT).
27. In a configuration file, a `#` after a value and quotation marks are parts of the value.
28. Setting `BusinessWeekStart` to the same day as `BusinessWeekEnd` is rejected.
29. An invalid `SerializedForm` is stored without a diagnostic.
30. A copied zone service continues to share its calendar settings with the source. A copied
    calendar service does not.
31. To split or join a kind that does not exist gives an empty text, not a rejection.
32. The number 0 as the clock argument (DSE-TIME-FALSE-ARGUMENT) is the same as no argument.
33. A holiday list for year 0 or for an absent year uses the year of the date value.

### 3.2 Scenarios with undecided results

These 159 scenarios have 520 undecided cases. They keep the observed result, and an implementation must
give it until the decision changes. Most of them have the tag `@undecided`.

| Feature | Scenario | Cases |
| --- | --- | --- |
| `arithmetic/arithmetic-calculation-modes` | An uppercase mode name is accepted and gives an empty difference | 1 |
| `arithmetic/arithmetic-calculation-modes` | A calendar result outside the year range does not complete for <case> | 3 |
| `arithmetic/one-call-functions` | The text profile reads interval text for <case> | 8 |
| `arithmetic/one-call-functions` | The text profile converts what it reads for <case> | 6 |
| `arithmetic/one-call-functions` | Reading a word list leaves the words it could not use for <case> | 1 |
| `arithmetic/one-call-functions` | Reading held text for <case> | 1 |
| `arithmetic/one-call-functions` | The text profile selects a calculation mode for <case> | 14 |
| `arithmetic/one-call-functions` | The text profile pairs dates and intervals for <case> | 3 |
| `arithmetic/one-call-functions` | A numeric mode must agree with the mode of an interval for <case> | 11 |
| `arithmetic/one-call-functions` | The text profile reports which operand it could not use for <case> | 4 |
| `arithmetic/one-call-functions` | The text profile formats old-style range patterns for <case> | 10 |
| `arithmetic/one-call-functions` | The text profile formats a business interval with range patterns | 1 |
| `arithmetic/one-call-functions` | Optional type and precision arguments for <case> | 2 |
| `arithmetic/one-call-functions` | A type word without precision takes the first pattern as precision | 1 |
| `arithmetic/one-call-functions` | A pattern needs no type or precision | 1 |
| `arithmetic/one-call-functions` | Formatting text that is no interval gives nothing | 1 |
| `arithmetic/one-call-functions` | The text profile reports why it cannot calculate for <case> | 13 |
| `calendar-checks/input-shapes` | Validate each unusual field list | 14 |
| `calendar-lengths/unusual-arguments` | Answer each unusual request | 28 |
| `calendar/calendar-positions` | A zero weekday occurrence is rejected | 1 |
| `completeness/edges` | Completeness after <setup> of <input> | 25 |
| `completeness/supplied-fields` | Read completeness flags without changing error state for <case> | 11 |
| `config-files/text-loading` | An invalid line stops loading after earlier settings took effect [CF-MALFORMED-TEXT] | 1 |
| `config-files/text-loading` | Trailing hash text is retained as part of a setting value [CF-INLINE-COMMENT-TEXT] | 1 |
| `config-files/text-loading` | Quotation marks are retained in a setting value [CF-QUOTED-VALUE-TEXT] | 1 |
| `config-files/loading` | An invalid line stops loading after earlier settings took effect [CF-MALFORMED-VALUE] | 1 |
| `config-files/loading` | Trailing hash text is retained as part of a setting value [CF-INLINE-COMMENT-VALUE] | 1 |
| `config-files/loading` | Quotation marks are retained in a setting value [CF-QUOTED-VALUE-VALUE] | 1 |
| `config-files/sections` | Empty names and empty values are reported per line | 1 |
| `configuration/settings` | Numeric date order is month first only for the exact value US | 5 |
| `configuration/settings` | The deprecated January-first flag chooses a week-one rule | 2 |
| `configuration/settings` | An unrecognised SerializedForm value is accepted and behaves as zero | 2 |
| `configuration/settings` | Turning the 24-hour work day off keeps the widened limits | 1 |
| `configuration/settings` | A capitalised recurrence range is accepted but supplies no limits | 1 |
| `configuration/settings` | The older zone setting selects a zone | 1 |
| `date-comparison/edge-cases` | Two instants in one repeated local hour are ordered | 1 |
| `date-comparison/order` | Compare unusual date text for <case> | 12 |
| `date-comparison/order` | Compare ordered six-field collections for <case> | 13 |
| `day-ordinal/invalid-day` | Unusual numeric values have the stated outcome | 1 |
| `epoch/epoch-edges` | Seconds outside the supported years and fractional seconds [<case>] | 2 |
| `epoch/epoch-edges` | Replacing an instant with one after year 9999 fails and keeps the value | 1 |
| `input-history/edges` | A date constructed from rejected text "<text>" keeps no source text | 2 |
| `input-history/edges` | A date constructed with empty text keeps no source text | 1 |
| `input-history/edges` | The remembered text is the accepted text "<text>" as given | 2 |
| `input-history/edges` | A text rejected for <reason> is not remembered | 2 |
| `input-history/edges` | An empty pattern text is not remembered | 1 |
| `input-history/edges` | A rejected empty <part> replacement leaves the remembered text | 2 |
| `input-history/remembered-text` | Read remembered source text for INPUT-FRESH | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-CONSTRUCTOR | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-VALID | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-SPACING | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-EMPTY | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-ABSENT | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-INVALID | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-REPARSE | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-DATE-ONLY | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-TIME-ONLY | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-DATE-FAIL | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-TIME-FAIL | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-PATTERN | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-PATTERN-FAIL | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-SET | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-CONVERT | 1 |
| `input-history/remembered-text` | Read remembered source text for INPUT-CLEAR-ERROR | 1 |
| `leap-years/invalid-and-outside` | Answer an invalid or unusual request for <case> | 12 |
| `leap-years/short-years` | Use the default short-year rule for <case> | 4 |
| `leap-years/short-years` | Apply an explicit short-year setting for <case> | 12 |
| `navigation/text-edges` | Requests at boundaries [<case>] | 8 |
| `navigation/text-navigation` | Extra clock components in a text request [<case>] | 1 |
| `navigation/value-navigation` | An extra argument is ignored | 1 |
| `nth-weekdays/edge-occurrences` | Fractional and negative-zero occurrences [<case>] | 3 |
| `value-lifecycle/calendar-and-zones` | A copied zone service keeps sharing its calendar settings | 1 |
| `value-lifecycle/value-state-and-errors` | VAL-009 Date reading with selector empty text | 1 |
| `value-lifecycle/value-state-and-errors` | VAL-009 Date reading with selector unrecognized text OTHER | 1 |
| `value-lifecycle/value-state-and-errors` | VAL-014 Replacing the day with 1 | 1 |
| `parse-cache/edges` | Pattern parsing refreshes previously read converted values | 1 |
| `parse-cache/edges` | An empty complete parse discards earlier converted values | 1 |
| `parse-cache/edges` | An empty date-only parse keeps earlier converted values behind its error | 1 |
| `parse-cache/edges` | Repeated date-only parsing never refreshes the converted value read first | 1 |
| `parse-cache/full-parse-reset` | Complete parsing refreshes all serialized values when none was read first | 1 |
| `parse-cache/full-parse-reset` | Complete parsing refreshes a previously read converted representation for <case> | 2 |
| `parse-cache/full-parse-reset` | Complete parsing refreshes values after both converted field records were read | 1 |
| `parse-cache/full-parse-reset` | A failed complete parse leaves no parsed-zone value after error clearing | 1 |
| `parse-cache/full-parse-reset` | A converted read after clearing a complete-parse error fails without a value for <case> | 2 |
| `parse-cache/full-parse-reset` | A successful complete parse recovers directly from a prior complete-parse error | 1 |
| `parse-cache/partial-parse-reset` | Partial parsing yields current representations when none was read first for <case> | 2 |
| `parse-cache/partial-parse-reset` | A prior parsed-zone read leaves converted results current for <case> | 2 |
| `parse-cache/partial-parse-reset` | A failed partial parse preserves the prior value behind its error for <case> | 2 |
| `parse-cache/partial-parse-reset` | Retrying without clearing the error resets partial-parse defaults for <case> | 2 |
| `parsing/date-text-truncated` | Interpret date text for <case> | 2 |
| `parsing/date-text-truncated` | Reject date text for <case> | 2 |
| `parsing/edges` | Acceptance of <text> in value | 4 |
| `parsing/edges` | The single digit zero is treated as empty text | 1 |
| `parsing/edges` | Other routes still read <text> with the option <option> | 3 |
| `partial-parsing-edges/date-only-zones-and-gates` | A selected delta or holiday spelling is full-parser-only for <case> | 2 |
| `partial-parsing-edges/leading-token-shapes` | An absent leading token can be consumed with a following date for <case> | 1 |
| `partial-parsing-edges/more-edges` | A prefix of <tokens> is accepted by text | 2 |
| `partial-parsing-edges/time-only-zones-and-fractions` | Time-only parsing of 24:00:00 resets the clock without advancing the date | 1 |
| `partial-parsing/date-and-time-parts` | Special and relative gates do not prevent the tomorrow spelling | 1 |
| `partial-parsing/leading-tokens` | Read an empty token collection for <case> | 1 |
| `partial-parsing/leading-tokens` | A disabled ISO route can still consume a date accepted by another route | 1 |
| `pattern-parsing/edges` | Reading of <text> with pattern <pattern> | 6 |
| `pattern-parsing/edges` | A later completeness check hides the duplicate reported for <pattern> | 8 |
| `pattern-parsing/edges` | The duplicate field <pattern> is reported under another field name | 4 |
| `pattern-parsing/edges` | A rejected pattern does not affect a later pattern on the same value | 1 |
| `pattern-parsing/edges` | An epoch with the zone text <zone> is rejected as an unknown zone | 3 |
| `pattern-parsing/explicit-patterns` | Keep the rejected Sunday-week composition visible for <case> | 2 |
| `pattern-parsing/explicit-patterns` | An invalid regular expression is rejected before a status is returned | 1 |
| `pattern-parsing/explicit-patterns` | NumericDateOrder changes after the percent-x pattern is used | 1 |
| `pattern-parsing/explicit-patterns` | Accept the numeric prefix of epoch text in <case> | 2 |
| `recurrence/arguments-and-written-forms` | An unreadable date value as anchor is accepted and fails later | 1 |
| `recurrence/one-call-functions` | Text recurrence requests keep their endpoint rule for <case> | 1 |
| `recurrence/one-call-functions` | Text description mode preserves the normalized recurrence text for <case> | 1 |
| `recurrence/one-call-functions` | The text function describes and lists a bounded recurrence | 1 |
| `recurrence/one-call-functions` | The text function lists written weekdays | 1 |
| `recurrence/one-call-functions` | The text function returns no description for <case> | 1 |
| `recurrence/one-call-functions` | The text function returns one empty item for an unreadable anchor | 1 |
| `recurrence/one-call-functions` | A yearly function call for <case> | 1 |
| `recurrence/one-call-functions` | A serialized recurrence with modifiers lists differently for <case> | 1 |
| `recurrence/one-call-functions` | A monthly function call honours its limits for <case> | 1 |
| `recurrence/one-call-functions` | The text recurrence function accepts a modifier argument <case> | 3 |
| `recurrence/frequency-grammar` | A one-attempt impossible February selection is rejected | 1 |
| `recurrence/lifecycle` | Positional arguments after a skipped modifier are shifted for <case> | 3 |
| `recurrence/lifecycle` | A textual first optional parse argument leaves a contradictory state | 1 |
| `recurrence/modifiers` | Modifier shape and case can change the outcome | 1 |
| `recurrence/modifiers` | Replacing modifiers after an anchor clears the requested anchor | 1 |
| `recurrence/modifiers` | A rejected modifier update leaves an error until full recurrence replacement | 1 |
| `recurrence/retrieval` | An event past year 9999 is rejected | 1 |
| `recurrence/retrieval` | Leap-day years have no preceding clamped event | 1 |
| `rendering/date-directive-edges` | A trailing zero character is kept | 1 |
| `rendering/repeated-rendering` | A directive follows the mode that is set when it is rendered | 1 |
| `rendering/week-numbering` | Week numbering on 2040-12-31 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 2041-01-01 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 2039-01-01 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 2038-12-31 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 2037-12-31 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 2036-12-29 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 2005-01-01 in POSIX mode | 1 |
| `rendering/week-numbering` | Week numbering on 9999-12-30 in POSIX mode | 1 |
| `replace-time/edge-cases` | Unreadable time text is rejected by the text profile: <case> | 2 |
| `value-serialization/unusual-requests` | Short and unusual requests | 6 |
| `value-serialization/unusual-requests` | Alternative spellings of a request | 5 |
| `value-serialization/edge-cases` | A UTC reading beyond the supported years fails: <case> | 2 |
| `week-count-edges/unusual-years` | Count the weeks of an unusual year | 5 |
| `week-rules-edges/calendar-requests` | Answer a calendar week request | 24 |
| `week-rules-edges/first-weekday-overrides` | Give a week number with a first-weekday argument | 64 |
| `week-year-starts/unusual-years` | Find the week-year start for an unusual year | 4 |
| `year-day-conversions/unusual-inputs` | Short-year interpretation for <case> | 1 |
| `year-day-conversions/unusual-inputs` | A leap day in a common year is rejected | 1 |
| `year-day-conversions/edges` | Out-of-range and fractional ordinals [<case>] | 1 |
| `zone-names/unusual-requests` | Answer an unusual sequence | 12 |
| `zone-names/discovery` | Environment variable giving seconds east of UTC | 1 |
| `zone-names/discovery` | A variable holding an offset text | 1 |
| `zone-names/discovery` | A missing command field is skipped | 1 |
| `zone-names/discovery` | Offset of the process clock | 1 |
| `zone-names/discovery` | Negative offset of the process clock | 1 |
| `zone-names/discovery` | An unreadable local zone file is skipped | 1 |
| `zone-names/resolution` | A civil date keeps zones whose periods contain it | 1 |
| `zone-periods/edges` | Instants outside the stored data have no period for <case> | 3 |

## DL-07: limits of the zone data file

- The data file has explicit changes up to the year 2037, and a POSIX TZ footer for later times. The
  footer is `-` (none) for a zone whose last rules have a day form that the generator does not
  write (for example `Sun>=2` that is not a multiple of 7 plus 1). The reader of DL-08 must use the
  footer, or the last explicit type if there is none.

## DL-05 adapter note

- `calendar/calendar-positions`, "A zero weekday occurrence is rejected": the step of the scenario reads
  `value` of the answer before it checks `completed`. The adapter therefore adds `"value": null` to a
  rejected `nth-weekday` answer of `calendar.call`. The answer is still `completed: false` with its error code.

## DL-09: order of zones for an abbreviation or an offset

The scenarios of `zone-names` name the first zone for ambiguous requests (for example `CST`,
`IST`, `+00:00:00`, `CST` with `+08:00`). The IANA data has no such order. The library uses this
rule: the zones of `WELL_KNOWN` in `src/zone/names.rs` first (New York, Chicago, Lisbon, London,
Kolkata, Taipei), then the zones with more periods of that abbreviation or offset and kind, then
the name. An offset without a kind lists standard time before daylight time; with a civil date,
daylight time comes first (the scenario with `2040-01-15` and `-05:00`). An alias in a request
decides alone. `LMT` and abbreviations with digits or signs are not abbreviations.

## DL-10: ISO date forms

The ISO forms are a list of templates in `src/parse.rs` (`ISO_TEMPLATES`). Each text fits at most
one template. Decisions where the scenarios are silent: a text that fits no template is
`parse/unrecognized`; a date that does not exist (month 13, ordinal 366 in a common year, week 53
in a year with 52 weeks, weekday 0 or 8) is `parse/invalid-date`. ISO weeks start on Monday and week
one contains January 4, whatever the week settings say. `---D` (one digit) is a weekday of the
current week, `---DD` (two digits) is a day of the current month.

## DL-11: text dates, decisions where the scenarios are silent

* Only the shapes in the documentation of `parse::parse_date_text` are accepted. All other shapes
  are rejected: a blank between month name and day (`Feb 29`), a two-digit year before a joined
  month and day (`40 Feb29`, a scenario with the tag `@undecided`), a year of three digits, a day
  or month of more than two digits, and a separator at the start, at the end or twice in a row.
* Without `MonthYearOrder`, `Feb2040` reads day 20 and year 40 (scenario with the tag
  `@undecided`); `2040Feb`, `Feb/2040` and `2040/Feb` are rejected. With `first` or `last` a month
  name with a four-digit number alone is a month and year. `last` gives 23:59:59 of the last day.

## DL-19: estimated conversion of a business interval

Scenario case `DELTA-CONVERT-ALL` (`arithmetic/interval-changes.feature`), kind `estimated`, text
`1:2:3:4:5:6:7 business`, expects the fields `1:2:3:4:5:6:6`. The same text converted to
`approx`, and the same fields in the standard mode converted to `estimated`, keep all seven
seconds. No length of the business year, month, week or day that the other scenarios fix
(`%dyd`, `%hyM`, `%syw`, `%Mym`, `DELTA-CONVERT-ALL` exact and semi) gives the missing second.
Tag: @undecided. Only this scenario of DL-19 is open. The owner decided (question
36a8212d-507c-40f3-a336-a7899ef74a0c, option 2) that the rule is not known and must not be guessed.

* Input: `1:2:3:4:5:6:7 business`, convert to type `estimated`.
* Expected fields: `1:2:3:4:5:6:6`.
* Result of our rule: `1:2:3:4:5:6:7`. The library keeps the fields, so the 7 seconds stay.

`tools/spec_enabled.sh DL-19` deselects this one scenario and runs the 208 others.

## DL-12: decisions for text forms

- A number alone that is no ISO date and no `HHMMSS` clock is read as a count of seconds after the clock (`1`, `02292040`); the text `0` is empty.
- A decimal hour (`16.05`) is a fraction of the hour (16:03:00) unless `PeriodTimeSeparator` is `1`.
- `now` and `epoch N` ignore a zone suffix; all other forms read their wall time in the zone of the suffix.
- `Sunday 15th` and `22nd Sunday` are the Nth such weekday of the year. ISO week 53 is always accepted and rolls into the next year.
- A repeated local time is read as daylight time first.

## DL-17: rendering decisions

The scenarios of `rendering/` fix these rules. The library follows them with one rule each, and
no case is stored.

| Directive | Rule |
| --- | --- |
| `%o` | The instant plus the offset of the period without its daylight saving hour. Outside daylight saving time, a zone that uses daylight saving time today (its POSIX footer has a daylight saving part) gives its standard offset of today; any other zone gives the offset of the period. |
| `%L`, `%U` | Without POSIX mode: the week-year and week number of the week rule of the settings with Sunday as first day of the week (a week-year of 52 or 53 weeks). |
| `%W`, `%U` | With POSIX mode: the count of weeks of the calendar year. Days before the first first-day of the week are week 00 (year 1, which has no year before it, shows 52). Week 53 stays 53. |
| `%l` | A date from six calendar months before the clock up to, not including, six months after it shows the time; any other date shows the year. |
| Pattern `%%0` at the end | The zero after `%%` at the end of the pattern is dropped (scenario `Unfinished, empty and unknown directives`). |
| Unknown selector | A well-formed selector `%<X=N>` outside its domain stays as written. |
| Repeated local hour | A local time that the zone shows twice renders in standard time when the text has no zone name. |

## DL-18: pattern parsing decisions

`src/pattern.rs` follows these rules. No case is stored.

| Topic | Rule |
| --- | --- |
| Directives | Letters that are no directive (`%l`, `%n`, `%<A=3>`) stay as written and match as text. A percent sign before another sign is that sign. A percent sign at the end is dropped. |
| Completeness | A date needs month and day, or a day of the year. A year alone is accepted and not used (the date is the date of the clock). A time needs hour and minute. A week date needs year and week. Incomplete patterns are reported before repeated fields. |
| Repeated fields | The ISO week year and the Sunday week year count as the year. The ISO week and the Sunday week count as the month. |
| Week dates | The week gives its first day. A weekday of the pattern must be that day, so `%L-%U-%w` with weekday 1 gives `pattern/wrong-weekday`. |
| Epoch | `%s` is an instant and `%o` is a local time in seconds. `%s` with `%Z` is `pattern-error/unknown-zone`. The text `0` is empty. |
| Unknown zone word | A word of capital letters that no zone knows is read by its first letter, with the table of military zone letters in RFC 822, section 5.1 (signs as in that text). The word `XYZ` gives +11:00. |
| Meridiem | Only English has `%p` words. |
| Regular expressions | `^`, `$`, `.`, classes, groups, alternation and the quantifiers `* + ? {n,m}` (also lazy). An invalid expression is rejected before any text is read. A search that needs more than 400000 steps does not match. |

## DL-13: offsets in date text

The module `src/offset_text.rs` reads `YYYY-MM-DD HH:MM:SS` and one zone part. The scenarios do not
say how the label of a bare numeric offset is chosen. The rule: take the first zone of the offset
preference list that has the offset at that instant. Use its abbreviation when a preference exists
for the offset, or when every zone that shows the abbreviation at that instant has the same offset.
Else use the numeric form. An offset that no zone has used, and that is a multiple of 15 minutes
within 14 hours, is supported and labelled `GMT` and the signed hours. A repeated local hour in a
zone name or a bare abbreviation takes the standard reading.

## DL-25 decisions (serialized values)

- Business durations carry days to weeks only when the weeks field is not zero (scenarios
  `VSE-BUSINESS-SPLIT-HOUR-CARRY` and `VSE-BUSINESS-SPLIT-DAY-NOT-TO-WEEK`). Standard durations always
  carry days to weeks.
- A duration read as a value keeps hours as written (no carry to days), unlike split and join.
- The option `mode` of a split or join of a `delta` is ignored; only the kind `business` selects
  business units.

## DL-14 notes

- The word tables of French, German, Swedish and Dutch (CLDR 49.1.0) give months, weekdays, the
  words for yesterday, today and tomorrow, and the clock forms of the scenarios (`midi`, `mittag`,
  `16h30`, `16u30`, `kl 16:30`). A German day number can end with a period (`1. März`).
- The scenario `["x", "2040-02-29"]` reads a first token of one letter as a military zone
  letter with the table of the pattern parser (`x` is +11:00). This is only in the leading-token
  read.

## DL-24: navigation

- The first given clock field decides the step: hour = one day, minute = one hour, second = one
  minute. Fields before it keep the start value; fields after it are 0. A clock with no field and
  no weekday steps to the next or previous whole minute.
- Mode 1 with a weekday accepts the start day at any clock time. Mode 2 without a weekday
  accepts the start itself. Mode 2 with a weekday needs another time on the same day in the
  direction of the move.
- A stored value needs a clock list of three items when it has no weekday. A text request accepts
  fewer items and, as its only clock argument, a text such as `18:15` or an hour as `0`.
- A result that the zone skips, or at or before `0001-01-01 00:00:00`, is an error. A repeated
  wall time gives the later (standard time) instant.

## DL-20: duration rendering

- The two-letter forms `%yv`, `%yd`, `%yh`, `%yt` (unit, then `v` field, `d` field with lower
  fields, `h` higher fields with the field, `t` all) count only the fields of one group. Exact
  mode: years with months, weeks with days, hours with minutes and seconds (business: days with
  hours, minutes and seconds; weeks alone). Semi mode joins days with hours. Approx mode joins all.
- Without a number of decimals the forms `d`, `h` and `t` show none. `.N` in the pattern wins.
- A colon field may have a fraction; it spreads to the lower units like a fraction in words.
- A duration with only negative fields shows one sign in front of its stored text.

## DL-27 decisions

- The filters `ibd`, `nbd` and `iw1` to `iw7` exist now because the scenarios of DL-27 use them. They read the work week of the settings; holidays and all other modifiers belong to DL-28 and DL-29.
- A first `next` or `previous` that starts at a stored bound must end inside the bounds; otherwise the lookup is refused (`dates/out-of-range`).
- An interval event before the anchor has no event when the anchor day does not exist in that month; after the anchor the day is clamped.

## DL-28 decisions

- A holiday definition is a date with a year, a date without a year, or a recurrence `FREQUENCY*MODIFIERS*RANGE*START*END`. A definition that no form reads is skipped.
- Recurrence modifiers in holiday definitions: `ibd`, `nbd`, `iw1` to `iw7` filter; `dwd` moves the event to the nearest working day, and a tie goes to the earlier day. Another name makes the definition unusable. These modifiers count only the work week and the holidays without modifiers as non-working days, so a holiday never depends on itself.
- `RANGE` is not read. `START` and `END` bound a recurrence only when both are dates. A bounded recurrence is read over its own dates once for each of the years from one before to two after the listed year (so the scenario with `***` shows four labels).
- The list of a year reads recurrences one year before and after, because a modifier can move an event over a year boundary. A recurrence with modifiers or bounds that needs a year above 9999 gives no holiday (year 9999).
- Years 1 and below, and 10000 and above, give an empty list. The library function `Calendar::list` answers a year outside 1 to 9999 with `dates/out-of-range`; year 1 gives an empty list.
- A dated holiday replaces a yearly or recurring holiday of the same non-empty name in the same year; two dated holidays of the same name in one year keep the first.
- A year argument that is a fraction or a non-empty text is rejected (`@undecided` scenarios). Year `0`, `null`, `""` or no argument use the year of the stored date, or the year of the clock when the date is missing or invalid.
- A holiday name stands for its date in a parse, also with the year before the name (`2042 Launch Day`).
- The action `working` with a time check is not implemented yet (DL-33).

## DL-29 decisions

- Modifiers run in list order on each candidate event; a filter that refuses ends the event. The time of day is kept by every move, also by `easter`.
- `pdN`, `ndN`: the weekday N (1 Monday to 7 Sunday) before or after the event, never the event itself; `ptN`, `ntN` also accept the event. `wdN`: the weekday N in the week of the event (first weekday of the settings). `fdN`, `bdN`: N days. `fwN`, `bwN`: N working days; `fwN` from a non-working day starts at the next working day, `bwN` counts back from the day itself. `iwN`, `nwN` filter by weekday.
- `cwd`, `cwn`, `cwp`: the closest working day other than the event itself. Ties go to the later day for `cwn`, to the earlier day for `cwp`, and by the setting `tomorrow first` for `cwd` and `dwd`. `dwd` keeps a working event. `nwd`, `pwd` keep a working event and else move to the next or previous working day. A working day is a day of the work week without a holiday; `ibd` and `nbd` use the same rule.
- Counts: `pd`, `pt`, `nd`, `nt`, `wd`, `iw`, `nw` take 1 to 7; `fd`, `bd` take 0 to 1000000; `fw`, `bw` take 0 to 100000. A move out of the years 1 to 9999 gives no event.
- `easter` uses the Gregorian rule for every year from 1.
- A change of the modifiers that succeeds clears the anchor (`@undecided` scenario). A rejected change keeps the list and stores the error; several values without a leading `+` clear the list and store the error; no value keeps the list and stores the error.
- A listing with limits applied after the modifiers looks at candidates in a wider window and keeps the moved events inside the limits. With limits applied before the modifiers, or a stored bound set that way, the candidates are compared with the limits.

## DL-40 decisions

* A language that is not available (for example Hungarian) keeps the English names, as the
  scenario for Hungarian shows. The setting `Language` keeps the text that was given.
* A day ordinal outside 1 to 31 is rejected with `set/invalid-arguments`; the scenarios have no
  such case.
* The setting `FixedClock` also accepts a hyphen between date and time (`2040-02-28-10:20:30`).
* A short month or weekday name can end with a period (`Sept.`); the period is removed.

## DL-41 decisions

* A phrase of Danish, Norwegian or Swedish is read by translating its words to English
  (`WordTable::to_english`) and then reading the English grammar. An English keyword in such a
  phrase (`tomorrow`) is rejected (`parse/unrecognized`), as the scenarios require.
* `sidste mandag` (Danish) and `siste mandag` (Norwegian) give the Monday before today, as
  decision 15 of section 4 says; `forrige`, `förra` and `senaste` mean the English `last`.
* Norwegian `på` and `hver 3.` are not read, because the scenarios reject them.
* `%v` of these languages is the shortest start of the weekday name that no other weekday has
  (`O`, `To`), and `%p` is `FM` or `EM`.

## DL-31: conversions, working time and events

- `offset-preference` of the session answers `[0]` for a stored preference (the scenario step
  needs 0); the abbreviation form answers `[]`. The library keeps `[]` for both.
- A text conversion reads an abbreviation as the first matching zone that uses it at the wall time
  of the date (`CST` in July is `Asia/Taipei`); if no zone uses it then, as the first matching
  zone (`EDT` in January is `America/New_York`). An offset text such as `-0500` is a fixed place.
- `next` and `previous` with zero days go forward to the first working time. With the time check,
  a result outside the working hours goes forward. The end of working hours is inclusive.
- `nearest` takes the working day with the smallest distance; a tie follows `NearestPrefersLater`.
- An event is `DATE` or `DATE ; N unit`. A date without a clock time is one whole day, a date with a
  clock time and no length is one hour. Event totals (`total`) are not read: the action is rejected.
- A wrapper with the date as text (`as_text`) answers code 4.

## DL-45: Polish, Russian, Turkish

- The word tables are in `src/language/polish.rs`, `russian.rs` and `turkish.rs`. The set is not
  finished: 144 of the 156 scenarios pass. The 12 scenarios of the phrase tables (relative dates
  with words, times of day, durations and frequencies in these three languages) do not pass,
  because the phrase grammar of these languages is not written. `tools/spec-enabled/DL-45.txt`
  is therefore not added.
- With the encoding `ascii`, a text that is not ASCII is not a date (`среда` is rejected). Letters
  with accents are matched without the accent (`sroda` finds `środa`, `carsamba` finds `çarşamba`).
- The English day words (`tomorrow`) are not words of a language that has its own day words.
- Polish February is `luty` in all names; `lutego` is accepted as a short form in a parse.

## DL-44: Portuguese, Romanian, Spanish

- The weekday letters (`%v`) for the days that no scenario shows are a guess in the style of the
  shown ones: Portuguese `T`, `Sx`, `Sa` (Tuesday, Friday, Saturday); Romanian `Ma`, `J`, `V`, `S`;
  Spanish `Ma`, `V`, `S`.
- A phrase is translated word by word into English words; a word that is not in the table of the
  language rejects the phrase. Numbers up to ten are known as words. Spanish `cada día` and
  Portuguese `último domingo de março` are accepted (decision of 2026-12-26, as in DL-54).
- Portuguese `a` means `in` in a date phrase (`a 3 dias`) and `ago` before a number in a duration
  (`a 5 dias`); `à` means `ago` in both.
- Romanian `luni` is the unit months after a number and Monday elsewhere.
- A language with a phrase table does not accept the English day words (`tomorrow`).

## DL-42 decisions

- Dutch, German and Finnish phrases (relative days, units, number words, connectors) are written as
  English words by `WordTable::to_english`, then the English parsers read them. A word that the table
  does not know stays as it is, so the phrase is rejected (`eilen` in Finnish, `om 17 uh 45` in Dutch).
- The Finnish table accepted `yesterdayeilen` and not `eilen`; DL-54 reverses this (see the DL-54 decisions).
- A language with its own day words rejects the English day words (`tomorrow` in Dutch).
- Day ordinals: German and Finnish `N.`; Dutch `Nste` for 1, 8 and 20 to 31, `Nde` for the others.
- Dutch `%a` of Sunday is `zon`, `%b` of October is `oct`, `%b` of March is `maa`, and `%p` is `am`/`pm`;
  German `%p` is `FM`/`EM` and `%b` of January is `Jän`; the letters of `%v` follow the scenarios.
- A weekday followed by a month or `every` in a phrase gets the word `of` when the language has
  no word for it (Finnish `viimeinen perjantai joka kuukausi`).

## DL-43 decisions

- `lundi dernier` is the Monday before today (decision 15 of section 4). The scenario passes and the gate runs it.

## DL-39 decisions

- The scenario SCR-ARI-007 (`spec/features/scripted-cases/date-arithmetic.feature`) is @undecided by the owner. `tools/spec_enabled.sh` deselects it for DL-39 and expects 177 scenarios. Input: add(business 0:1:1:0:0:0:0, 2) on 2041-04-03 12:00:00. Answer of the scenario: 2041-02-27 08:00:00. Answer of the library: 2041-02-27 12:00:00. Reason: 2041-02-27 12:00:00 adds forward to 2041-04-03 12:00:00 exactly. The library keeps its answer.

## 4. Decisions of 2026-12-25

The owner decided: fix bugs, keep habits. Clear faults and silent acceptance of bad input become
errors or correct results. Deliberate conventions stay. The calls below are open to review; "unsure"
marks the ones to look at first. A scenario with the tag `@undecided` in section 3 that these
calls keep is now decided as recorded. Scenarios of finished tasks change only through the patches
in `tools/spec-changes/`. The expected results of the new scenarios that differ from the observed
behaviour come from calendar arithmetic and from these rules, not from an observation.

### Decisions on the open questions (rule: fix bugs, keep habits)

| Question | Call | Reason | Sure |
| --- | --- | --- | --- |
| 1 | keep | Week, length and leap-year questions are arithmetic of the proleptic Gregorian calendar and are defined for any year. Only a question whose answer would be a date outside years 1 to 9999 now gives no date. | unsure |
| 2 | fix | A year, month or day with a fraction is bad input. It is refused. | yes |
| 3 | keep | Month 0 means "the whole year". It is the documented way to leave the month out. | yes |
| 4 | keep in the calendar function, fix in date text | The first day of week 53 of a 52-week year is the end boundary of the year. A date text that names a week that does not exist is bad input and is refused. | unsure |
| 5 | fix | An invalid first weekday (0, 8, -1, a name, 1.5) is refused. An omitted, absent or empty one stays "not given". | yes |
| 6 | fix | The year text 00 follows the short-year setting, like every other two-digit year. | yes |
| 7 | fix | An uppercase mode name is refused. An accepted name with an empty difference was a silent wrong answer. | yes |
| 8 | fix | A clamped month-end or leap-day event exists before the anchor as it does after it. | yes |
| 9 | keep | The arguments of a recurrence are an ordered list. Position is the convention. | unsure |
| 10 | keep | An unreadable anchor is reported when the events are read. No wrong result is given. | unsure |
| 11 | fix | No event outside the stored range is given. | yes |
| 12 | fix | A change of the modifiers takes effect on the next listing. No old result is kept. | yes |
| 13 | fix | An interval of zero in all fields is refused. | yes |
| 14 | fix | A week date with a one-digit year is refused. The digit was ignored. | unsure |
| 15 | fix | Surprising results of language phrases are corrected: no hidden 15:00, "last Monday" is the Monday before today, "today" is the start of the day in every language. | yes |
| 16 | fix | "next week Sunday" is accepted when weeks start on Sunday. | unsure |
| 17 | keep | 24:00:00 is the ISO 8601 end of the day. | yes |
| 18 | keep | A single letter as a zone is the military zone letter convention. | unsure |
| 19 | keep | Date-only parsing reads no duration, so the options have nothing to do. | unsure |
| 20 | keep | A pattern without anchors is the convention. A pattern with no date or time field is now refused. | yes |
| 21 | keep | The code month-twice is a naming convention. | yes |
| 22 | fix (two parts), keep (one) | A Sunday-week or ISO-week date with a weekday is accepted, because the library writes such text. Text after epoch seconds is refused. A zone name beside epoch seconds stays refused. | unsure for the Sunday-week date |
| 23 | keep | Zone discovery depends on the computer. No portable correct answer exists. | unsure |
| 24 | fix | A zone name never says the opposite sign of its offset. Names of the Etc area follow the time zone database. | yes |
| 25 | keep | The first and last supported instants are a documented limit. | unsure |
| 26 | keep | The text interface reports every failed move as empty text. This is its refusal. | yes |
| 27 | keep | In a configuration file a comment starts only at the start of a line. | unsure |
| 28 | keep | A work week of one day is not allowed. The refusal is explicit. | yes |
| 29 | fix | An invalid serialized-form value is refused. | yes |
| 30 | keep | Sharing of settings between a zone service and its copy stays as recorded. | unsure |
| 31 | fix | Split or join of a kind that does not exist is refused. | yes |
| 32 | fix | The number 0 is not the same as no argument. It is refused. | unsure |
| 33 | keep | Year 0 or no year means "the year of the date value", like month 0. | unsure |

### Decisions on the new cases

| Class | Call | Rows | Sure |
| --- | --- | --- | --- |
| covered by the recurrence edge families | not exported | 5 | yes |
| host cache and raw-argument behaviour, not a portable requirement | not exported | 4 | yes |
| the setting that leads here is now refused | not exported | 3 | yes |
| covered by the refusal rows above | not exported | 2 | yes |
| difference that ends next to a skipped hour has no single answer | not exported | 2 | unsure |
| the limit itself is now refused | not exported | 1 | yes |
| a week that does not exist is refused in date text | refused | 13 | yes |
| an impossible or empty rule is refused, never hang | refused | 10 | yes |
| a digit of another script must not be silently dropped | refused | 9 | yes |
| an invalid setting value is refused | refused | 9 | yes |
| a result outside the range is refused, not a crash | refused | 8 | yes |
| "in 3 d": a single unit letter must not be read as a zone | refused | 7 | yes |
| a numbered weekday that does not exist is refused | refused | 6 | yes |
| a pattern with no date or time field is refused | refused | 6 | yes |
| every day is a holiday: refuse, never hang | refused | 6 | yes |
| eight digits that are not a date are refused | refused | 4 | unsure |
| an impossible fixed time is refused and not stored | refused | 3 | yes |
| an invalid value in pattern reading is refused | refused | 3 | yes |
| surplus text is refused | refused | 3 | yes |
| a week date with a one-digit year is refused | refused | 2 | unsure |
| a working day that ends when it begins is refused | refused | 2 | yes |
| an invalid pattern is refused, not a crash | refused | 2 | yes |
| overlong text is refused, never hang | refused | 2 | yes |
| text with no number or word is refused | refused | 2 | yes |
| universal time outside the range is refused (with the database sign) | refused | 2 | yes |
| an interval of zero is refused | refused | 1 | yes |
| no zone has this offset | refused | 1 | unsure |
| the first event inside the bounds is not lost | new result | 21 | unsure |
| Etc/GMT zones have the sign of the time zone database | new result | 19 | yes |
| day number with a period must not be read as an hour | new result | 17 | yes |
| a change that makes an impossible date or clock is refused | new result | 16 | yes |
| a changed setting or definition takes effect | new result | 13 | yes |
| an event definition must not be silently ignored (duration with colons, recurrence with a length) | new result | 12 | yes |
| a day of the year that does not exist gives no date | new result | 11 | yes |
| the last supported year works in zones with daylight time | new result | 9 | yes |
| joining words are not case sensitive | new result | 8 | yes |
| month-end and leap-day events also exist before the anchor | new result | 8 | yes |
| last weekday of a year | new result | 7 | yes |
| standard week numbers: days before the first week are week 00 | new result | 7 | yes |
| week-year and week number come from the same week | new result | 6 | yes |
| "last <weekday>" means the one before today | new result | 5 | yes |
| epoch seconds to date and back give the same number | new result | 5 | yes |
| two-digit year has a leading zero | new result | 5 | yes |
| "working days" are days, not seconds | new result | 4 | yes |
| a day.month.year date is a date, not a clock time | new result | 4 | yes |
| an impossible fixed time is refused and not stored | new result | 4 | yes |
| events near the first and last supported day are listed | new result | 4 | yes |
| no date result outside years 1 to 9999 | new result | 4 | unsure |
| "hence" is the future | new result | 3 | yes |
| "today" means the start of the day in every language | new result | 3 | yes |
| a refused setting keeps the old value | new result | 3 | yes |
| a short month name must not be taken as a weekday | new result | 3 | yes |
| a step of nothing next to a clock change must work | new result | 3 | yes |
| a query must not change the current time | new result | 2 | yes |
| decimal offsets are read | new result | 2 | yes |
| literal text is kept | new result | 2 | yes |
| usual written date is read | new result | 2 | yes |
| "one year ago" is one year | new result | 1 | yes |
| 24:00 is the next midnight | new result | 1 | yes |
| a day that no month has is refused | new result | 1 | yes |
| a week date with any weekday can be read by pattern | new result | 1 | yes |
| a week that does not exist is refused in date text | new result | 1 | yes |
| century of year 1, no hang | new result | 1 | yes |
| no event is listed two times | new result | 1 | yes |
| no rounding loss | new result | 1 | yes |
| the library reads back the week date that it writes | new result | 1 | yes |
| the sign of epoch seconds is used | new result | 1 | yes |
| the standard reading of a repeated clock is the standard rule | new result | 1 | yes |
| two digits with a leading zero | new result | 1 | yes |
| universal time is kept through a repeated hour | new result | 1 | yes |
| with a period as time separator, two fields are hours and minutes | new result | 1 | yes |
| zero duration can be written as 0 | new result | 1 | yes |

Habits that stay as observed, although a first reading finds them unusual:

- A period after the hour is a decimal mark (17.06 is 17:03:36) unless the period is the time separator.
- A number of fewer than eight digits that is no date and no clock is a count of seconds from now.
- Letter zones have the signs of RFC 822.
- Text output is Unicode. The output encoding setting does not change it. (unsure)
- Turkish day numbers are written as cardinal words. Portuguese weekdays use the short everyday name.
- February alone is written in the nominative in Polish, because the month names of other scenarios use it. (unsure)
- Blanks and leading zeros around a number in a setting are allowed.
- "11:15 p" reads p as a zone letter. (unsure)
- A plain day step over a clock time that does not exist leaves that day out. (unsure)
- Wording that is not known (for example "every other day", "every Tuesday") is refused. (unsure for "every Tuesday")
- A number-order setting with any value but the month-first one means day first. (unsure)

### Wording that was refused and is now accepted or stays refused

A wording that was refused before is accepted when it is clear: it follows the word lists of its language.

Sources of words: the CLDR 49.1.0 files in `data/cldr-49.1.0/` (all lengths: wide, short and narrow names, day periods, the relative phrases of dateFields.json, the unit forms in its patterns, the date formats and the "at a time" formats) and the words that accepted scenarios of the same language already use.

A text is accepted when all its words come from these sources and are put together by these rules only:

1. A letter with a separate combining mark reads like the composed letter (Unicode canonical equivalence).
2. A word with its accents left out reads like the word, and Norwegian `idag`, `imorgen`, `igår` read like the two words.
3. The linking words and articles of the standard date format of the language (de, del, den, года, le, la, el) are permitted.
4. The standard ordinal mark of the language is permitted on a day number (1º, 1r, 1e, 1°, 1-е).
5. First or last, a weekday and a month (a counted weekday), where the case forms of the words are in the lists.
6. A listed relative phrase or pattern, also with "a" or "one", or with no number for one (rok temu, год назад); a listed phrase with its preposition left out (overmorgen for i overmorgen).
7. A time with a listed day period, "at" word, hour word or hour mark (Uhr, h); with such a word a period separates hours and minutes.
8. Listed unit forms joined with "and".
9. "Every" and "last day of every month" only with the "every" word that the language already uses, also in another case form.

All other wording stays rejected: a synonym that is in no list, a colloquial idiom, a word for noon, "every", "daily" or "working day" that the language does not already have.

Counts of the 503 rows:

| Language | Accepted | Rejected |
| --- | --- | --- |
| catalan | 19 | 4 |
| danish | 38 | 4 |
| dutch | 10 | 3 |
| english | 6 | 0 |
| finnish | 29 | 11 |
| french | 23 | 1 |
| german | 19 | 6 |
| italian | 20 | 2 |
| norwegian | 27 | 3 |
| polish | 30 | 7 |
| portuguese | 47 | 9 |
| romanian | 39 | 1 |
| russian | 33 | 1 |
| spanish | 34 | 4 |
| swedish | 28 | 3 |
| turkish | 29 | 13 |
| Total | 431 | 72 |

Rejected rows:

- EL-DA-TIME-001: middag
- EL-DA-TIME-002: kl. 12 middag
- EL-DA-TIME-004: ved midnat
- EL-DA-JOIN-006: i morgen middag
- EL-DE-REL-024: kommenden Montag
- EL-DE-REL-026: vorigen Montag
- EL-DE-DUR-017: 5 Arbeitstage
- EL-DE-DUR-018: 5 Werktage
- EL-DE-REP-002: täglich
- EL-DE-REP-003: alle 3 Tage
- EL-FI-DAY-024: lokakuun 2041 ensimmäinen maanantai
- EL-FI-DAY-025: ensimmäinen maanantai lokakuussa 2041
- EL-FI-DAY-026: viimeinen maanantai lokakuussa 2041
- EL-FI-REL-014: 3 päivän kuluttua
- EL-FI-REL-018: 2 viikon kuluttua
- EL-FI-REL-020: 5 tunnin kuluttua
- EL-FI-REL-021: 6 kuukauden kuluttua
- EL-FI-REL-024: seuraava maanantai
- EL-FI-DUR-017: 5 työpäivää
- EL-FI-DUR-018: 5 arkipäivää
- EL-FI-DUR-020: 3 päivän kuluttua
- EL-FR-DUR-018: 5 jours ouvrés
- EL-IT-REL-012: ieri l'altro
- EL-IT-REP-002: tutti i giorni
- EL-CA-REL-015: en 3 dies
- EL-CA-REL-019: en 2 setmanes
- EL-CA-REL-022: en 5 hores
- EL-CA-DUR-017: 5 dies laborables
- EL-NO-TIME-002: middag
- EL-NO-TIME-004: ved midnatt
- EL-NO-DUR-017: 5 virkedager
- EL-SV-TIME-004: vid midnatt
- EL-SV-REP-002: var 3:e dag
- EL-SV-REP-003: var tredje dag
- EL-NL-REL-023: aanstaande maandag
- EL-NL-TIME-002: middag
- EL-NL-REP-002: iedere dag
- EL-PL-DUR-017: 5 dni roboczych
- EL-PL-REP-001: codziennie
- EL-PL-REP-002: każdego dnia
- EL-PL-REP-003: co dzień
- EL-PL-REP-004: co 3 dni
- EL-PL-REP-005: co trzeci dzień
- EL-PL-REP-006: ostatni dzień każdego miesiąca
- EL-PT-REL-015: daqui a 3 dias
- EL-PT-REL-017: 3 dias atrás
- EL-PT-REL-019: daqui a 2 semanas
- EL-PT-REL-021: 5 horas atrás
- EL-PT-REL-025: 1 ano atrás
- EL-PT-REL-031: semana que vem
- EL-PT-REL-035: ano que vem
- EL-PT-DUR-017: 5 dias úteis
- EL-PT-REP-001: todos os dias
- EL-RO-REP-004: o dată la 3 zile
- EL-ES-REL-013: antes de ayer
- EL-ES-DUR-017: 5 días laborables
- EL-ES-DUR-018: 5 días hábiles
- EL-ES-REP-002: todos los días
- EL-RU-REP-002: ежедневно
- EL-TR-DAY-027: Ekim 2041'in ilk pazartesisi
- EL-TR-DAY-028: ilk pazartesi Ekim 2041
- EL-TR-REL-011: yarından sonra
- EL-TR-REL-013: önceki gün
- EL-TR-REL-015: şu an
- EL-TR-REL-027: önümüzdeki pazartesi
- EL-TR-REL-030: haftaya
- EL-TR-REL-033: seneye
- EL-TR-DUR-017: 5 iş günü
- EL-TR-REP-001: her gün
- EL-TR-REP-002: her 3 günde bir
- EL-TR-REP-003: 3 günde bir
- EL-TR-REP-004: her ayın son günü

Calls that are not certain (reason in brackets):

- Rejected working-day words (not in any list; `Werktage` also includes Saturday in Germany): DE-DUR-017/018, ES-DUR-017/018, CA-DUR-017, PT-DUR-017, NO-DUR-017, PL-DUR-017, TR-DUR-017, FI-DUR-017/018, FR-DUR-018.
- Rejected although a native speaker uses them daily: DE täglich, alle 3 Tage, kommenden, vorigen; NL aanstaande, iedere dag; FI kuluttua, seuraava; PT daqui a, atrás, semana que vem, ano que vem, todos os dias; ES todos los días, antes de ayer; IT tutti i giorni, ieri l'altro; RU ежедневно; SV var tredje dag; all Polish and Turkish repetitions.
- Accepted although one part is not listed exactly: NO idag, imorgen, igår; DA/NO/SV overmorgen, forgårs, övermorgon, förrgår without the preposition; SV förra måndagen; RO luni viitoare; CA vinent (CLDR has it only for a quarter); NO sist (CLDR short form "sist man.").

### DL-64 correction: short-year setting 0 in leap-year requests

The short-year setting 0 is a window that starts 0 years before this year, so `00` is 2100. 2100 is
not a leap year. The expected flag of `LY-SHORT-0-BASE` and `LY-SHORT-0-TEXT` in
`spec/features/leap-years/short-years.feature` is 0, and `tools/spec-changes/DL-64.patch` has the
same change. No other expectation changed.

### DL-58: scenario conflict found

Scenarios that read `Then the request is "refused"` (for example `CAL-SET-001` to `CAL-SET-016` in
`edge-calendar/field-updates.feature` and `CAL-END-146` in `edge-calendar/month-ends.feature`) need the
reply `{"value": "refused"}`, but `Then the request is refused` in other scenarios needs
`{"rejected": ...}` for the same kind of action. One reply cannot do both. The 17 scenarios are open.

### DL-61: scenario conflict found in event lengths

`edge-business/events.feature` reads `2040-06-01 10:00:00 ; 2:00:00` (case `Clocklike`) as an event of two
hours. `zones-business/events.feature` skips `2040-03-14 at 14:00 ; 1:30:00` (`Long Call`) and
`Mar 16 14:00 ; 1:30:00` (`Yearly Delta`): the expected lists have no such event. One reader cannot do both.
The library has two constructors: `EventSet::new` skips a start with a length `H:M:S`, and
`EventSet::with_clock_lengths` reads it. The adapter of `edge-business` uses the second one. The short
length `+H:M:S` (`Noon`) is read by both. The owner may decide which behaviour the library keeps.

### DL-54: native wording of Dutch and Finnish

Dutch and Finnish read their own phrase words through the word lists of the table (as German does).
Words come from the scenarios and from `data/cldr-49.1.0/`. Decisions:

- Dutch `uur` after a clock time is dropped (`om 5:06 uur`, `17.06 uur`). Next to `geleden` or `over`
  it stays the unit hours (`5 uur geleden`).
- A Dutch day number can end in `e`, `de` or `ste` (`1e oktober`).
- Finnish `klo` before `17.06` reads a period as the time separator. `ap` and `ip` are before and
  after noon.
- Finnish `eilen` is yesterday (CLDR `fi` word; DL-54 patches `phrases.feature`). The older
  `yesterdayeilen` form is rejected now.
- Finnish `kesa` and `heina` (without dots) are the short month names written by `%b`.

### DL-53: native wording of Danish, Norwegian and Swedish

The word lists of the three tables grow with words of `data/cldr-49.1.0/` and of the scenarios.
Decisions:

- `i dag`, `i morgen`, `i går`, `overmorgen`, `forgårs` (and the Swedish `övermorgon`, `förrgår`)
  are read with and without the preposition; `nu` and `nå` mean now.
- The article `den` and the word `for` or `för` before a length of time, and `og` or `och`
  between lengths, are dropped.
- `kl.` (with the period) is the clock word. A bare hour after a clock word is the full hour
  (`klokken 12` is 12:00).
- Norwegian `kl. 17.06` keeps the decimal reading (17:03:36, EL-NO-TIME-013); Danish and Swedish
  `kl. 17.06` read the period as the time separator.
- The letters `å` and `ø` read like `a` and `o` when the accent is left out (`lordag`, `mandag`).
- Swedish `1:a`, `2:a`, `3:e` before a month are the day number; the definite forms `måndagen`,
  `dagen`, `månaden` read like the indefinite ones.

### DL-55 change of two Catalan rows

`tools/spec-changes/DL-55.patch` changes two rows of `spec/features/languages/phrases.feature`.
By rule 2 (a word with its accents left out reads like the word), `d'aqui a 2 mesos` is accepted and
gives `2040-04-28 10:20:30`, the same as `d'aquí a 2 mesos`. By rule 8 (listed unit forms joined with
"and"), `1 any 6 mesos` has the value `1:6:0:0:0:0:0`. There is no exact-accent flag.

### DL-60 decisions

- Interval text shows a sign on a field only when the field before (the last one not zero) has the other sign.
- A colon text with seven fields needs all seven written; an empty field needs a shorter form (`::::::1` is refused).
- A lone number word (`one`) counts seconds, like a lone digit text.
- A repeated wall-clock reading reached by adding days is the earlier instant, also in a zone with a negative saving.
- Finding the start for an interval takes back weeks, then years and months, then days that were added; days that were taken away go back before the months.
- A semi or approx difference over a skipped reading is counted again without the clock change, so that adding it leads to the second date.

### DL-59: edge cases of zones

- A rule change that falls on the first instant of a zone line is made. Its clock reading uses the
  offset of the line before, which was running when the line ended.
- A zone that still uses an offset or label comes first in a list; then `WELL_KNOWN`; then more periods; then name.
- `std` and `dst` change only the order of the list. `stdonly` and `dstonly` filter.
- A label after an offset (`-0600 EST`) that no zone uses with that offset is rejected.
- In a session, `compare` and the non-exact differences read both dates on the clock of the first
  zone, so the two readings of a repeated hour are equal and have a semi difference of zero.

### DL-50: edge cases of durations, patterns, repetitions and bad input

- A pattern read shows the wall time of the zone that the text names (`+05:30`, `Europe/Paris`, `EDT`, `Z`). The instant is the same as before.
- `%w` accepts 1 to 7 only; `%G`/`%L` weeks outside the weeks of the year are refused in pattern text.
- With `%H` and `%p`, an hour above 12 with PM is refused; an AM mark with such an hour is accepted and ignored.
- Text of more than 1000 words, or with a run of more than 1000 blanks inside it, is refused. Pattern text may have 100000 characters.
- `-0`, `+0` and `-1` (one digit with a sign) are seconds from the clock. Longer signed numbers keep their date meaning.
- Spec change (owner decision 2f187fa5, `tools/spec-changes/DL-50.patch`): the DL-18 example `%G-%W` | `2040-53` (`spec/features/pattern-parsing/edges.feature`) moves from the accepted table to the refused table with `pattern/invalid-date`. A date text that names a week that does not exist is refused, for each pattern (same rule as EP-PAT-072). There is no special rule for a literal W before `%W`.
## DL-63 decisions

- The scenario DG2-PAR-004 (`spec/features/reading-more/parsing.feature`) is @undecided by the owner (section 3). `tools/spec_enabled.sh` deselects it for DL-63 and expects 59 scenarios. Input: parse `2041-01-01 -0400 EST`. Answer of the scenario: `2041-01-01 10:04:00`. Answer of the library: `2041-01-01 04:00:00` (the offset alone decides the instant). No rule gives 10:04:00, so the library has no code for it.
- A label after an offset that a zone shows as an abbreviation, but with a different offset (`+0900 EST`), is `parse/invalid-in-zone`. A bare zone name there (`+0900 MET`) is not recognized (`value/no-value`).

## DL-62 part 3: decisions of the recurrence session

- A rule of an `edge.session` recurrence is in the numeric form; a phrase is refused there (REC-LIM-027, -030, -031).
- With the range setting `none`, no stored limit and no temporary limit, a rule that is not a fixed date lists nothing (REC-LIM-065).
- The attempts limit counts each period without an answer in a search for the next event (REC-LIM-049 to -053).
- A day range that counts from both ends of the month is refused when the period of the anchor has a day on a skipped local time and the list has an event; a list with no event stays empty (REC-LIM-074, -075, SCR-RFL-008).
