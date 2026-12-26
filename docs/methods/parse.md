
## short_year

Calculates: the year of a two-digit text under a short-year rule. Equation: with `window(s) = s + ((two - s) mod 100)` (non-negative remainder), `Window(n)` gives `window(current - n)`, `StartYear(s)` gives `window(s)`, `PresentCentury` gives `100 * floor(current / 100) + two`, `Century(n)` gives `100 n + two`. Symbols: years are integers; `two` is 0 to 99. No error.

## parse_iso_date

Calculates: a date `[year, month, day]` from a complete or truncated ISO 8601 text. Steps: ISO week rules (week start Monday, week one contains January 4) are built and `parse_iso_date_with` is called. Error: `ParseInvalidDate` if the rules cannot be built, else the errors of that function.

## parse_iso_date_with

Calculates: a date from an ISO template text with given week rules. Steps: an empty text is `ParseEmpty`; the first template of `ISO_TEMPLATES` that reads the whole text gives the parts (year, month, day, ordinal, week, weekday); omitted parts come from `today`, a two-digit year follows the rule; a form that stops at the year, month or week gives the first day of the period; a result outside years 1 to 9999 or a date that does not exist is `ParseInvalidDate`; a text of no template is `ParseUnrecognized`.

## parse_date_text

Calculates: a date from free date text, with the ISO forms tried first. Steps: calls `parse_date_text_with` with `allow_iso` true. Errors: `ParseEmpty`, `ParseUnrecognized`, `ParseInvalidDate`.

## parse_date_text_with

Calculates: a date and an end-of-day flag from date text with digits, separators and month names. Steps: an empty text is `ParseEmpty`; with `allow_iso` the ISO forms are tried and the first success returned; else the text is split into number and month pieces with a shape string. Without a month name the shapes `n/n` (month and day, year from today), `n/n/n` and `n:n:n` are read; a first number of four digits is year first and month then day; otherwise the order is day then month unless the context has the US order. With a month name the digits are day and year by the shape; a four-digit number alone is a year only when the setting `MonthYearOrder` is set (then the first day or the end of the last day of the month is given). The date must exist (year 1 to 9999, month 1 to 12, day within `calendar::days_in_month`). Errors: `ParseEmpty`, `ParseUnrecognized`, `ParseInvalidDate`.
