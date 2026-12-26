# Methods: business

Source: `src/business.rs`. A `Calendar` has the usable holiday definitions, the working week (a mask of
7 weekdays, Monday first), the working hours in seconds `(hs, he)`, and a cache of year lists.

## calendar-new

Calculates: a calendar from definitions, a context and a word table. Steps: the working week runs from
`business_week().first` to `.last`, wrapping after Sunday, and sets the weekday mask. The hours are
`(0, 86400)` when all hours are set, else the business day start and end. Each `(definition, name)` is read:
a text with `*` as a recurrence; else a date (with a year: a dated holiday; without: a yearly one); else
the general date parser (a dated holiday). A definition that no form reads is skipped. Gap: no published
source; the forms come from the scenarios.

## calendar-hours

Returns the pair `(start, end)` of the working day in seconds after midnight. No error.

## calendar-len

Returns the number of usable definitions. No error.

## calendar-is_empty

Returns `len() == 0`. No error.

## calendar-list

Calculates: the holidays of a year, sorted by date, each with its labels. Steps: year outside 1 to 9999 is
`DatesOutOfRange`; year 1 gives an empty list. Dated holidays of the year come first (the first one per
name); a yearly holiday gives its date when the month has that day; a recurrence gives the events of the
years `year − 1` to `year + 1` (to `year + 2` with bounds), moved by the modifiers (`ibd`, `nbd`, `dwd`,
`iwN`), and keeps those inside the year. A name that has a dated entry hides its yearly or recurring
entries. Same dates merge their labels. At most 64 years are cached. Gap: set by the scenarios.

## calendar-labels_on

Calculates: the holiday names of a day. Definition: the labels of the entry of `list(year)` with that
date; empty for no holiday or a year out of range. No error.

## calendar-is_working_day

Definition: a day is working when its weekday is in the work week and `labels_on` is empty. No error.

## calendar-is_working_moment

Calculates: whether a moment is a working moment. Steps: check the fields are a valid date and time
(`DatesOutOfRange`); not a working day gives false; without `check_time` true; else
`hs ≤ second_of_day ≤ he` (both ends count).

## calendar-next

Calculates: the moment `offset` working days after the first working moment at or after `fields`.
Steps: `adjusted` (a working moment: inside the hours it stays; before the hours it moves to `hs`;
after them, or on a non-working day, to `hs` of the next working day; without `check_time` only the
day moves); then `step` moves one day at a time in the direction and counts only working days; more than
4000 consecutive non-working days is `DatesOutOfRange`. The clock fields of the start are kept. Gap: set
by the scenarios.

## calendar-previous

As `calendar-next` but `step` walks backward from the adjusted moment. Offset 0 gives the same moment as
`next`. Gap: set by the scenarios.

## calendar-nearest

Calculates: the working day nearest to a date with the time unchanged. Steps: a working day stays.
Else test distances 1 to 4000 days; at each distance the day after and the day before are tried; a tie
goes to the later day when `later` is true (the argument, else the setting `NearestPrefersLater`), else
to the earlier. No working day within the search is `DatesOutOfRange`. Gap: set by the scenarios.

## calendar-is_standard_week

Definition: true when the work week is Monday to Friday. No error.
