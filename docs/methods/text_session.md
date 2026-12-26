# Text session

Methods of `src/text_session.rs`. Gap: no published source; the session protocol is from the scenarios.

## shown

Calculates: Shows six date fields as `YYYY-MM-DD hh:mm:ss` with zero padding.

## new

Calculates: Makes a session over the default configuration with no kept value.

## set

Calculates: Applies one setting to the configuration; false when a diagnostic is reported.

## load

Calculates: Applies the lines of a configuration text; false when a line gives a diagnostic.

## get

Calculates: Gives the value of a setting; an unknown name gives empty text.

## read

Calculates: Reads a date text with the skip options, the configured zone and the language words; a failure gives a refusal code.

## read_pattern

Calculates: Reads a date text with a pattern in the configured zone; a failure gives a refusal code.

## read_onto

Calculates: Reads a text onto a base date, with or without the time; a failure gives a refusal code.

## kept_read

Calculates: Does `read` and keeps the shown local date when the text is accepted.

## kept_read_pattern

Calculates: Does `read_pattern` and keeps the shown local date when accepted.

## kept_read_onto

Calculates: Does `read_onto` on the kept date and keeps the result when accepted.

## kept_value

Calculates: Gives the kept date text, or none.

## write

Calculates: Writes a date text with each pattern; an unreadable date gives empty texts.

## duration

Calculates: Reads a duration text and gives its shown form and kind, or none.

## duration_write

Calculates: Writes a duration text with each pattern; an unreadable text gives empty texts.

## read_bytes

Calculates: Reads a date text given as bytes. With a named encoding it decodes under that encoding; otherwise it tries UTF-8 and then the encodings of the language, and the first reading that gives a date wins. An unknown encoding or invalid bytes give the refusal `unrecognized`.

## repeat

Calculates: Lists the dates of a repetition text between two limits. The limits are read as date texts of the session; the repetition words follow the language. A limit or a repetition that is not read gives none.

## shift

Calculates: Adds a duration text to a date text under the settings of the moment of the call. A business duration moves in working time (working week, working hours, holidays). A date or duration that is not read, or a sum that no working time reaches, is refused.

## working

Calculates: Tells whether a date text is a working moment (with the clock) or a working day (without it) under the working week, the working hours and the holidays now in force. A date that is not read gives none.
