# Methods: text_session

Source: `src/text_session.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## shown

Calculates: the text `YYYY-MM-DD hh:mm:ss` of six fields. Steps: one `format!` with zero padding (year 4 digits). No error.

## TextSession new

Calculates: a session. Steps: no bytes encoding, the default `Config`, no kept value. No error.

## TextSession set

Calculates: applies one setting and reports success. Steps: `Config::set` with a fresh `Report`; success means no invalid line and no diagnostic. After a success, a setting `Language` clears the bytes encoding; a setting `Encoding` keeps its first comma part (trimmed, or none when empty) as the bytes encoding. No error value; the result is a flag.

## TextSession load

Calculates: applies the lines of a configuration text. Steps: `Config::load_text` with a fresh `Report`; true when no invalid line and no diagnostic. No error value.

## TextSession get

Calculates: a setting as a typed value. Steps: `Config::get_typed`; an unknown name gives the empty text value.

## TextSession read

Calculates: the accepted record of a date text. Steps: each option name must be accepted by `Options::skip` (else `Refused("failure")`); the words come from the language setting; `parse_instant` reads the text; a success becomes `Accepted` (value, universal time, zone abbreviation) through `from_parsed`; an error becomes `Refused` with a short reason (`empty`, `wrong-weekday`, `unrecognized`, ...; `failure` for the rest).

## TextSession read_bytes

Calculates: the record of date text given as bytes. Steps: with a named bytes encoding, `encoding::decode` and then `read` (an unknown or invalid encoding gives `Refused("unrecognized")`); without one, UTF-8 and then the candidates of the language (`encoding::auto_candidates`) are tried in order, and the first reading that gives a date wins; when none gives a date the result is the first refusal.

## TextSession read_pattern

Calculates: the record of a text read with a pattern. Steps: `parse_with_pattern` with the settings; on a success the UTC second is shown in the zone of the settings (`Etc/UTC` when unset) through `period_at_utc`; a missing period gives `Refused("invalid-in-zone")`; no match or a bad pattern gives `unrecognized`; an empty text gives `empty`; a wrong weekday gives `wrong-weekday`.

## TextSession read_onto

Calculates: the record of a text read onto a base. Steps: read the base and the text with `parse_instant` (a bad base gives `failure`); with `time` true the date comes from the base and the clock from the text, else the date from the text and the clock from the base; the combined fields go through `from_parsed` without a source zone.

## TextSession kept_read

Calculates: `read`, and keeps the value of an accepted result. Steps: `read`, then `keep` stores the shown value when the record is `Accepted`.

## TextSession kept_read_pattern

Calculates: `read_pattern`, and keeps an accepted value. Steps: as `kept_read`.

## TextSession kept_read_onto

Calculates: `read_onto` with the kept value as base. Steps: the base is the kept value, or the text `now` when none is kept; then `read_onto` and `keep`.

## TextSession kept_value

Calculates: the kept value. Steps: the stored text as a borrowed string, or `None`.

## TextSession write

Calculates: a date text written with each pattern. Steps: `parse_instant` reads the date; `moment_in_text_zone` gives the moment (in the zone that the text names, with the abbreviation chosen by searching nine steps of 30 days each way for a period with the wanted abbreviation); each pattern is rendered by `render`; an unreadable date gives an empty text for each pattern.

## TextSession repeat

Calculates: the dates of a repetition text between two date texts. Steps: both limits and `now` are read with `read` and split into six numbers; the repetition text goes through the words of the language to English; `Recurrence::set_frequency_words` and `dates` list the dates with the default week rules and a search limit of 100; the dates are shown as text. `None` when a limit or the repetition is not read.

## TextSession duration

Calculates: the field text and the kind name of a duration text. Steps: option `nonormalize` sets no normalising, any other option is a mode word; the word `and` is dropped; the words go to English; `Interval::parse` with the schedule of the settings; result `field_text` and the mode name. `None` on a parse error.

## TextSession duration_write

Calculates: a duration written with each pattern. Steps: `Interval::parse` with default options and the schedule of the settings; each pattern is rendered; an invalid duration gives empty texts.

## repeat

Calculates: Lists the dates of a repetition text between two limits. The limits are read as date texts of the session; the repetition words follow the language. A limit or a repetition that is not read gives none.

## shift

Calculates: Adds a duration text to a date text under the settings of the moment of the call. A business duration moves in working time (working week, working hours, holidays). A date or duration that is not read, or a sum that no working time reaches, is refused.

## working

Calculates: Tells whether a date text is a working moment (with the clock) or a working day (without it) under the working week, the working hours and the holidays now in force. A date that is not read gives none.
