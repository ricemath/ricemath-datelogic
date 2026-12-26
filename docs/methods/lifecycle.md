
## Kind name

Calculates: the name of a kind. Steps: `date`, `duration` or `recurrence`. No error.

## Kind from_name

Calculates: the kind of a name. Steps: exact match of `date`, `duration`, `recurrence`; else `None`.

## ItemKind from_name

Calculates: the item kind of a name. Steps: `calendar-service` and `zone-service` give the services; any other name goes to `Kind::from_name` and is wrapped as a value kind. Unknown names give `None`.

## Via from_name

Calculates: the way to make an item from its name. Steps: exact match of `constructor`, `child`, `shortcut`, `independent`, `service`, `service-constructor`; else `None`.

## Item create

Calculates: a new item (value or service) and its configuration handle. Steps by way: `Constructor` needs a kind, shares the configuration of the source or makes a fresh one with zone service; `Child` takes the kind of the source and shares its configuration; `Shortcut` needs a kind and shares the configuration; `Independent` takes the kind of the source and copies its configuration; `Service` needs a source and a service kind and shares the configuration; `ServiceConstructor` makes a fresh configuration (zone service unless a calendar service), shares the configuration of the source when there are no settings and the kind is not a calendar service, else copies it. The settings pairs are applied through the configuration (a refusal is an error). A value kind gets an empty value and, when text is given, a parse whose error is stored in the item. Error: `SetInvalidArguments` for a missing source or kind, a kind that does not fit the way, or a refused setting.

## Item item_kind

Calculates: the kind of an item. Steps: a value gives `Value(kind)`; a service gives `ZoneService` if it has zones, else `CalendarService`. No error.

## Item as_value

Calculates: the value of an item. Steps: `Some` for a value, `None` for a service. No error.

## Item as_value_mut

Calculates: the value of an item for change. Steps: as `as_value`, with a mutable borrow. No error.

## Item services

Calculates: two flags, calendar service and zone service, that an item offers. Steps: a value gives both; a service gives its zone flag and no calendar flag. No error.

## Item add_holiday

Calculates: nothing; it adds a holiday (date text and name) to the shared configuration. Steps: borrow the configuration for change and call `Context::add_holiday`. If the borrow fails nothing happens. No error.

## Item configure

Calculates: a change of one setting of the shared configuration. Steps: `Config::set` with a reader that finds no file; any diagnostic or invalid line is an error. Error: `SetInvalidArguments`.

## Item setting

Calculates: the typed value of a setting. Steps: `Config::get_typed`; a text value of the settings `serializedform`, `periodtimeseparator`, `repeatsearchlimit`, `posixdirectives`, `nearestpreferslater` and `januaryfirstrule` that reads as a number is given as a number. Errors: the configuration error for an unknown name; `SetInvalidArguments` if the configuration is borrowed.

## Item setting_names

Calculates: the names of all settings. Steps: `Config::names()`. No error.

## ValueItem kind

Calculates: the kind of a value from its body (date, duration or recurrence). No error.

## ValueItem predicates

Calculates: three flags (is date, is duration, is recurrence). Steps: compare the kind with each. No error.

## ValueItem input

Calculates: the text that the value was last given. Steps: returns the stored input (set by `parse` and `set_frequency`). No error.

## ValueItem error

Calculates: the stored error. Steps: for a recurrence the error of the recurrence, else the error of the item; `None` when there is none.

## ValueItem take_error

Calculates: the stored error, and optionally clears it. Steps: read as `error`; with `clear` set the item error to none, clear the recurrence error, and return `None`; without it return the error.

## ValueItem parse

Calculates: the value from text. Steps: the input is stored; a date is read by `parse_date` (three readings: as written, in the local zone, in UTC, by `read_date`; empty text is `ParseEmpty`), a duration by `read_duration` with the business day of the settings, a recurrence by `Recurrence::parse`. On success the error is cleared; on failure the error is stored, the value is emptied (a recurrence gets an empty frequency). Error: the parse error of the kind.

## ValueItem set_field

Calculates: the value with one named field replaced. Steps: a date has `y`, `m`, `d`, `h`, `mi`, `s` (long names also); a duration `y`, `mo`, `w`, `d`, `h`, `mi`, `s`; a date must still exist (checked through epoch seconds); a recurrence is refused. A failure empties the value and stores the error. Errors: `SetUnknownField` (date), `SetUnknownOption` (duration), `ValueNoValue`, `SetInvalidDate`, `SetInvalidArguments`.

## ValueItem set_date

Calculates: the date replaced by six fields. Steps: exactly six fields, checked through epoch seconds; the one reading is used for all three slots (as written, local, UTC). Errors: `SetInvalidArguments` (wrong count or kind), `SetInvalidDateArgument`.

## ValueItem parse_time

Calculates: a date with a new time of day. Steps: `read_time_text` reads `HH`, `HH:MM` or `HH:MM:SS`; the date of the value is kept; `24:00:00` is `00:00:00` of the same day, or of the next day (by day number) when `keep_end_of_day` is set; the result must exist. Errors: `ParseUnrecognized` (other text, or a value without a date), `SetInvalidArguments` (not a date).

## ValueItem serialized

Calculates: the stored text of the value. Steps: a date is written by `date_text` from the reading chosen by the selector (`local`, `gmt`, else as written) in the form of the setting `serializedform`; a duration is its seven fields joined with `:`; a recurrence is its frequency text. A date without a value gives `""` and stores `ValueNoValue`.

## ValueItem fields

Calculates: the ordered fields. Steps: a date gives its six fields of the selected reading, a duration its seven fields, a recurrence an empty list. A date without a value gives an empty list and stores `ValueNoValue`.

## ValueItem configure

Calculates: a change of one setting of the shared configuration, as `Item::configure`. Error: `SetInvalidArguments`.

## ValueItem set_frequency

Calculates: the frequency of a recurrence. Steps: the text is stored as input and `Recurrence::set_frequency` is called with the environment of the configuration; a new frequency clears the bounds, the base and the modifiers. Errors: `ParseInvalidFrequency`, `SetInvalidArguments` (not a recurrence).

## ValueItem set_date_field

Calculates: the start, the end or the base of a recurrence from date text. Steps: the text is read by `parse_instant` with the configuration and made a civil date; the result (also an error) goes to `Recurrence::set_field`. Errors: the parse error, `SetInvalidArguments`.

## ValueItem set_date_value

Calculates: as `set_date_field`, from a date that is already read. Steps: the result goes to `Recurrence::set_field`; a failed read stores its error in the recurrence. Errors: the error of the date, `SetInvalidArguments`.

## ValueItem store_error_code

Calculates: nothing; it stores an error by its code. Steps: look up the code in `Error::ALL`; an unknown code is not stored. No error.

## ValueItem parse_pattern

Calculates: a date read with a pattern. Steps: only a date accepts it (else `Rejected`); `parse_with_pattern` reads the text; the three readings are the fields at the offset of the pattern value, in the local zone (UTC when no zone), and in UTC. Result: `Done`; an invalid regular expression is `Rejected`; no match empties the value and gives `Failed`; a `pattern-error/` error gives `Code`; another error is stored, the value emptied, and `Failed` given.

## ValueItem civil

Calculates: the date of a date value as civil fields (the reading as written). Errors: `ValueNoValue` without a value, `SetInvalidArguments` for another kind.

## ValueItem read_civil

Calculates: civil fields from date text with the configuration of the value. Steps: `parse_instant` with English words and default options, then `DateValue::from_parsed(..).fields()`. Error: the parse error.

## ValueItem occurrences

Calculates: the dates of a recurrence between two limits. Steps: calls `Recurrence::dates` with the environment of the configuration; the stored error of the search stays in the recurrence. Errors: those of the search, `SetInvalidArguments`.

## ValueItem occurrence

Calculates: the event with an index. Steps: calls `Recurrence::nth`. Errors: those of the search.

## ValueItem occurrence_step

Calculates: the next or previous event. Steps: calls `Recurrence::step` with the direction. Errors: those of the search.

## ValueItem set_modifiers

Calculates: the modifiers of a recurrence. Steps: the values are joined with `,` and passed to `Recurrence::set_modifiers`. Errors: `ModifiersUnknownModifier`, `SetInvalidArguments`.

## ValueItem recurrence_date

Calculates: the start, end or base of a recurrence as shown text. Steps: `Recurrence::field` and `shown`; `None` when not set. Error: `SetInvalidArguments` (not a recurrence).

## ValueItem modifier_list

Calculates: the modifiers as a list. Steps: the modifier text is split at `,`, each part trimmed, empty parts dropped. Error: `SetInvalidArguments` (not a recurrence).

## parse_date_only

Calculates: Reads a date from a text and keeps the clock of the value. Without a value the clock is midnight. A value that is not a date, or a text that is not read, gives an error.

## change_zone

Calculates: Shows the value in another zone. The first reading becomes the wall time there. Without a value, with an unknown zone, or when the instant has no period in the zone, it gives an error.
