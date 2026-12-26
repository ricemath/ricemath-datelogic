# Methods: settings

Source: `src/settings.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Context new

Calculates: a context with the defaults. Steps: language English, no encoding, US numeric order, no month-year order, short year window 89, omitted time midnight, no period separator, first weekday 1, week one `jan4`, business week 1 to 5, business day 08:00 to 17:00, not all hours, nearest prefers later, no holidays or events, repeat range none, search limit 100, serialized compact, no POSIX directives, system clock, no zone. No error.

## Context fixed

Calculates: the fixed context of the scenarios. Steps: `new`, then zone `Etc/UTC`, fixed clock 2040-02-28 10:20:30 and the business day start 09:00. No error.

## Context set

Calculates: one setting by name. Steps: trim and lower-case the name; the work is done on a copy and the copy replaces the context only when the setting is accepted, so an error changes nothing; `restoredefaults` gives `Context::new`; other names check and store the value (language, encoding, orders, short-year rule, weeks, business day and week, repeat, serialized form, POSIX directives, clocks, `tz`). Errors: `SetUnknownOption` for an unknown name; `SetInvalidArguments` for a value that the setting does not permit.

## Context keep_clock

Calculates: puts a clock back. Steps: stores the given clock. No error.

## Context use_system_clock

Calculates: the system clock again. Steps: the clock is `Clock::System`. No error.

## Context add_holiday

Calculates: adds a holiday. Steps: pushes (date text, name); the text is not checked here. No error.

## Context add_event

Calculates: adds an event. Steps: pushes (date text, name). No error.

## Context holidays

Calculates: the holidays in the order added. Steps: the stored list. No error.

## Context events

Calculates: the events in the order added. Steps: the stored list. No error.

## Context get

Calculates: a setting as text. Steps: trim and lower-case the name; one `match` gives the text of each stored setting (booleans `1`/`0`, times `hh:mm:ss`, rule names, `C`/`Cnn`/`Cnnnn` for short-year rules); an unset value gives an empty text. Error: `SetUnknownOption` for an unknown name and for the names that only act (`RestoreDefaults`, `SettingsFile`, `Clear*`, `JanuaryFirstRule`).

## Context clock

Calculates: the clock of the context. Steps: the stored value. No error.

## Context zone

Calculates: the zone of the context, or `None`. Steps: the stored value. No error.

## Context business_week

Calculates: the first and last day of the work week (1 Monday to 7 Sunday). Steps: the stored value. No error.

## Context business_day

Calculates: the start and end of the working day. Steps: the stored value. No error.

## Context all_hours

Calculates: whether every hour of a working day is a working hour. Steps: the stored value. No error.

## Context nearest_prefers_later

Calculates: whether a tie in the nearest working day goes to the later day. Steps: the stored value. No error.

## Context first_weekday

Calculates: the first weekday, 1 to 7. Steps: the stored value. No error.

## Context week_one_rule

Calculates: the week-one rule. Steps: the stored value. No error.

## Context us_order

Calculates: whether `1/2/2040` reads month first. Steps: the stored value. No error.

## Context month_year_order

Calculates: the reading of a month with a four-digit year: `None` (not allowed), `Some(true)` first day, `Some(false)` last moment. Steps: the stored value. No error.

## Context short_year_rule

Calculates: the rule for a two-digit year. Steps: the stored value. No error.
