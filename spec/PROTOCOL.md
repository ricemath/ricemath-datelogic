# Adapter protocol

The scenarios in `spec/features/` do not call the library directly. The step files in
`spec/steps/` change each scenario into requests. They send the requests to a separate program,
the *adapter*, and compare the answers with the scenario. This file describes the requests and
the answers. It is sufficient to write an adapter.

The adapter of this repository is `src/bin/datelogic-adapter.rs`.

## 1. The two documents

The adapter reads one JSON document from standard input until the end of the input:

```json
{"family": "calendar", "requests": [{"op": "calendar.call", "function": "days-in-month", "profile": "calendar", "args": [2040, 2]}]}
```

- `family` is the name of the feature folder.
- `requests` is an ordered list. Each request is an object with the member `op`.

The adapter writes one JSON document to standard output:

```json
{"results": [{"completed": true, "value": 29}]}
```

- `results` has one entry for each request, in the same order.
- `{"completed": true, "value": V}` gives a value. `null` is a value: it means "no result".
- `{"completed": false, "error": "CODE"}` means that the request is **rejected**.
- `{"completed": false, "error": "not-implemented"}` means that this version does not have the
  operation. The test then fails with the text "not implemented". Do not use this answer for a
  request that the specification rejects.

Rules:

- Each batch runs in a new process. State does not go from one batch to the next. In one batch,
  each request also starts with new state, unless this file tells you differently.
- Exit code 0 means that the document is complete. All other exit codes are a test failure.
- The environment has only `PATH`, `TZ=Etc/UTC`, `LANG=C.UTF-8` and `LC_ALL=C.UTF-8`.
- Text is UTF-8. Extra members in an answer have no effect, except where a section says
  "exactly these members".
- An answer comes in a short time. A request without an end is a defect. Reject it instead.
- A flag is `0`/`1` or `false`/`true` in requests. In answers, use the form in this file.

### 1.1 Action lists

Many operations have a list `actions`. The actions run in order on shared, named values. The
`value` of the result is a list with one record for each action, in the same order.

- One rejected action gives the record `{"rejected": true}` in its position (some families also
  accept a text there). The actions after it continue.
- One action that is not implemented makes the complete request `not-implemented`.

### 1.2 Forms of values

| Form | Description |
| --- | --- |
| shown date | `2040-02-29 16:05:09` |
| compact date | `2040022916:05:09`, that is `YYYYMMDDHH:MM:SS`. Text functions give this form by default. |
| field list of a date | `[2040, 2, 29, 16, 5, 9]`: year, month, day, hour, minute, second |
| field list of a duration | `[0, 0, 0, 2, 3, 0, 0]`: year, month, week, day, hour, minute, second |
| field text of a duration | `0:0:0:2:3:0:0`, the same order |
| offset | `-05:00:00` |
| weekday number | 1 = Monday to 7 = Sunday |

A date value can have an error and no value. Then its text is `""` and its field list is `[]`.

A number in an answer can be a JSON number. Give an integer without a fraction.

### 1.3 Profiles

A profile selects the group of public functions that a request uses.

| Profile | Meaning |
| --- | --- |
| `calendar` | the calendar service. Date arguments are one list, year first. |
| `text` | functions that take text and give text in one call. Date arguments are separate: month, day, year. |
| `value` | stored values: a date, a duration or a recurrence that keeps its state |

### 1.4 The fixed context

If a request does not set the context, use this one: English, zone `Etc/UTC`, fixed clock
`2040-02-28 10:20:30`, numeric dates with the month first, omitted time midnight, weeks start on
Monday, week one contains January 4, working days Monday to Friday 09:00 to 17:00, no holidays, no
events, short-year setting 89, time zone data 2026c.

The start of the working day in this context is 09:00, but the default of the setting is 08:00.
After `RestoreDefaults` the default applies. The operations of the families `configuration`,
`config-files` and `languages` get their settings in the request and start from the defaults.

### 1.5 Settings

The names ignore letter case. A query answers with the name in lower case.

| Setting | Values | Default | Meaning |
| --- | --- | --- | --- |
| `RestoreDefaults` | any | | sets all settings to their defaults |
| `SettingsFile` | path | | reads a configuration file (section 4.7) |
| `Language` | name or code | English | language of input and output |
| `Encoding` | name, or `input,output` | | character encoding. Text in this protocol is always UTF-8. |
| `NumericDateOrder` | `US`, other | US | `US`: month before day in `1/2/2040`. Other: day before month. |
| `MonthYearOrder` | empty, `first`, `last` | empty | how to read a month with four digits, for example `Jun1925` |
| `ShortYearRule` | `0` to `99`, `C`, `Cnn`, `Cnnnn` | 89 | number: a window that starts that many years before this year. `C`: the present century. `Cnn`: that century. `Cnnnn`: the hundred years that start there. |
| `OmittedTime` | `midnight`, `curr` | midnight | time of a date text without a time |
| `PeriodTimeSeparator` | `0`, `1` | 0 | `1`: a period can separate hour, minute and second |
| `FirstWeekday` | 1 to 7 | 1 | first day of a week |
| `WeekOneRule` | `jan1`-`jan7`, `dow1`-`dow7`, `firstweekday` | jan4 | `janN`: week one contains January N. `dowN`: week one contains the first weekday N of January. `firstweekday`: week one starts on the first `FirstWeekday` of January. |
| `JanuaryFirstRule` | `0`, `1` | | old form of `WeekOneRule`; gives the diagnostic `deprecated-setting` |
| `BusinessWeekStart`, `BusinessWeekEnd` | 1 to 7 | 1, 5 | working week |
| `BusinessDayStart`, `BusinessDayEnd` | time | 08:00, 17:00 | working hours |
| `BusinessDayAllHours` | `0`, `1` | 0 | `1`: a working day has 24 hours |
| `NearestPrefersLater` | `0`, `1` | 1 | direction of the first look for the nearest business day |
| `ClearHolidays`, `ClearEvents` | any | | erases the holidays or the events |
| `RepeatRange` | `none`, `year`, `month`, `week`, `day`, `all` | none | default range of a recurrence |
| `RepeatSearchLimit` | number | 100 | number of empty intervals that a recurrence search can pass |
| `SerializedForm` | `0`, `1`, `2` | 0 | form of the date text: `YYYYMMDDHH:MM:SS`, `YYYYMMDDHHMMSS`, `YYYY-MM-DD-HH:MM:SS` |
| `PosixDirectives` | `0`, `1` | 0 | `1`: some percent directives follow POSIX |
| `FixedClock` | `date[,dst][,zone]` | | "now" is this instant and does not move |
| `RunningClock` | the same, and `now,zone`, `zone,zone` | | "now" starts at this instant and moves |
| `TZ` | zone | | old form to set the zone |

`dst` in a clock setting is `std`, `dst`, `stdonly` or `dstonly`. `std` and `dst` are
preferences. `stdonly` and `dstonly` are conditions.

### 1.6 Error codes

A stored error is a short code, `STAGE/REASON`. An empty text means no error. Scenarios compare a
code only where they state one. In all other places the only rule is: empty or not empty.

| Stage | Reasons |
| --- | --- |
| `parse` (complete text) | `empty`, `unrecognized`, `invalid-date`, `invalid-in-zone`, `unknown-zone`, `wrong-weekday`, `weekday-not-allowed`, `two-times`, `offset-too-large`, `empty-duration`, `invalid-duration`, `non-numeric-field`, `invalid-frequency` |
| `date-only` | `empty`, `unrecognized`, `invalid-date`, `invalid-in-zone` |
| `time-only` | `empty`, `unrecognized`, `invalid-date`, `invalid-in-zone` |
| `pattern` (text does not agree with the pattern) | `empty`, `unrecognized`, `invalid-date`, `invalid-in-zone`, `wrong-weekday` |
| `pattern-error` (the pattern is not correct) | `year-twice`, `month-twice`, `day-twice`, `hour-twice`, `minute-twice`, `second-twice`, `weekday-twice`, `meridiem-twice`, `zone-twice`, `iso-year-twice`, `iso-week-twice`, `sunday-year-twice`, `sunday-week-twice`, `date-incomplete`, `time-incomplete`, `iso-week-incomplete`, `sunday-week-incomplete`, `unknown-zone` |
| `value` | `no-value`: a value was read, but there is none |
| `convert` | `unknown-zone`, `invalid-in-zone` |
| `set` | `invalid-arguments`, `invalid-date`, `invalid-date-argument`, `invalid-time-argument`, `unknown-field`, `unknown-option`, `unknown-mode`, `non-numeric-option`, `non-numeric-field` |
| `calculate` | `unusable-operand` |
| `modifiers` | `unknown-modifier` |
| `dates` | `reversed-range`, `out-of-range`, `search-limit` |
| `occurrence` | `invalid-start`, `invalid-end`, `invalid-base` |

## 2. Calendar families

### 2.1 `calendar.call`

Families: `calendar`, `calendar-checks`, `calendar-lengths`, `day-ordinal`, `epoch`, `leap-years`,
`nth-weekdays`, `weekdays`, `year-day-conversions`.

Request members: `function`, `profile` (`calendar` or `text`), `args` (ordered arguments).
Optional members: `short_year` (value for `ShortYearRule`), `language` (value for `Language`),
`first_weekday`, `week_one_rule`, and `repeat` (`true`: ask two times on one service and answer
with the second result).

| `function` | `args`, profile `calendar` | `args`, profile `text` | `value` |
| --- | --- | --- | --- |
| `leap-year` | year | year | 1 or 0 |
| `days-in-year` | year | year | number |
| `days-in-month` | year, month | month, year | number |
| `days-in-all-months` | year | year | list of 12 numbers |
| `weekday` | [year, month, day] | month, day, year | weekday number |
| `day-of-year` | [year, month, day] or with hour, minute, second | month, day, year, and the clock fields | 1 = January 1. With clock fields, a fraction of the day is added. |
| `date-of-ordinal` | year, ordinal | year, ordinal | `calendar`: three fields, or six for an ordinal with a fraction. `text`: always six fields. |
| `day-number` | [year, month, day], or one day number | month, day, year | the opposite form. Day 1 is 0001-01-01. |
| `nth-weekday` | year, N, weekday, optional month | | field list of a date, or `null` for no such day. A negative N counts from the end. |
| `epoch-seconds` | field list, or one number of seconds | month, day, year, hour, minute, second | seconds from 1970-01-01 00:00:00 UTC, or the UTC field list. `text`: the civil time is in the configured zone. |
| `epoch-seconds-utc` | | month, day, year, hour, minute, second | seconds; the civil time is in UTC |
| `ordinal-suffix` | | day | localized ordinal text, for example `22nd`; `null` for a day without one |
| `validate-date` | [year, month, day, hour, minute, second] | | 1 = valid, 0 = not valid |
| `validate-time` | [hour, minute, second] | | 1 or 0. `24:00:00` is valid. |
| `week-year-start` | year | | [year, month, day] of the first day of week one |
| `weeks-in-year` | year | | 52 or 53 |

An argument can be a number, a decimal text, `null` or an unusual value. The scenarios state which
of them are rejected. A family `weekdays` batch has more than one request; each has its own result.

### 2.2 `calendar.is-leap-year` (family `leap-years`)

Request: `profile`, `year`. Value: 1 or 0. One batch can have hundreds of requests.

### 2.3 `epoch.stored` (family `epoch`)

`actions` is a list of lists. All actions use one date value. Each record is the plain answer.

| Action | Answer |
| --- | --- |
| `["parse", text]` | status 0 or 1 |
| `["epoch"]` | seconds, or `null` without a value |
| `["set-epoch", seconds]` | status 0 or 1. The zone of the value does not change. |
| `["error"]` | error text |
| `["wall"]` | field list in the zone of the value |
| `["zone"]` | zone name |

### 2.4 Week operations

| Family | `op` | Request | `value` |
| --- | --- | --- | --- |
| `week-counts` | `calendar.week-counts` | `years`, `first_day`, `rule` | `{"first": [...], "repeated": [...]}`: weeks in each year, from the first and the second question for that year |
| `week-counts` | `calendar.week-of-date` | `dates` (texts), `first_day` | `{"numbers": [[v, t], ...], "unset": null}`: week number from a date value and from the text call. `unset` is the answer of a date value without a date. |
| `week-rules` | `calendar.week-pairs` | `years`, `first_day`, `rule`, `dates` ([month, day] pairs) | `[[year, [[week-year, week], ...]], ...]` |
| `week-rules` | `calendar.week-starts` | `years`, `first_day`, `rule`, `weeks` | `[[year, [[week, year, month, day], ...]], ...]` |
| `week-count-edges` | `calendar.week-count-sequence` | `steps` | one record for each step |
| `week-year-starts` | `calendar.week-start-sequence` | `steps` | one record for each step |

`calendar.week-of-date` numbers a week in the year of the date itself. A date in the last week of
the year before gives 0, and a date in week one of the next year gives 53.

The two sequence operations use one calendar service for all steps. A step is one of these:

- `{"kind": "configure", "setting": [name, value]}` gives `{"outcome": "accepted"}` or
  `{"outcome": "rejected"}`. A rejected setting keeps the value before it.
- `{"kind": "count", "arguments": [...]}` gives exactly `{"count": N}` or `{"rejected": true}`.
- `{"kind": "start", "arguments": [...]}` gives `{"fields": [year, month, day]}`, or exactly
  `{"rejected": true}`.

### 2.5 Family `week-rules-edges`

`calendar.week-edge` uses `jan4` and Monday. The value is exactly `{"value": V}` or
`{"rejected": true}`.

| `shape` | Other members | V |
| --- | --- | --- |
| `forward` | `argument_shape`: `date-list` (with `argument_value`, a date field list) or `absent` | [week-year, week] |
| `inverse` | `arguments`: [week-year, week] | [year, month, day] |
| `raw-arguments` | `arguments`: the arguments of the call. One date list is a forward call, two numbers are an inverse call. | as above |

`calendar.week-setting` changes one setting. Request: `setting` (`FirstWeekday` or `WeekOneRule`),
`value_shape` (`value`, `absent` = `null`, `missing` = no value given), `value`. Value:
`{"after": {"first_day": N, "week_one_rule": R}, "control_week": [week-year, week]}`.
`control_week` is the week pair of 2040-01-01 after the change.

`calendar.week-number-override` gives the week number of a date with an explicit first weekday.
Request: `interface` (`value` or `text`), `rule`, `configured_first`, `civil_date`,
`override_shape` (`value`, `omitted`, `absent`), `first_weekday`. Value: the week number.

## 3. Parsing families

Families: `parsing`, `completeness`, `partial-parsing`, `partial-parsing-edges`, `pattern-parsing`,
`parse-cache`, `input-history`. All use the operation `session`.

Request: `config` and `actions`. All members of `config` are optional:

| Member | Values |
| --- | --- |
| `zone` | name of the local zone |
| `clock` | the fixed clock, `YYYY-MM-DD HH:MM:SS`, in UTC |
| `date_order` | `month-day` or `day-month` |
| `default_time` | `midnight` or `curr` |
| `language`, `encoding` | as the settings |
| `two_digit_year` | as `ShortYearRule` |
| `month_year` | `default`, `first` or `last` |
| `period_time_separator` | `1` |
| `holidays` | list of lines `DATE = NAME` |

Each action has the member `do`. An action on a stored date value has the member `on`, the name of
the value. Its record has these members:

- `ret`: the answer of the action
- `error_before`, `error_after`: the stored error of the value before and after the action
- `rejected`: only for a rejected action. Then there is no `ret`.

| `do` | Other members | `ret` |
| --- | --- | --- |
| `new` | `on`, optional `text` | `null`. Makes a date value; with `text` it also parses the text. |
| `parse` | `on`, `text`, optional `options` | 0 = success, 1 = failure |
| `parse-date` | `on`, `text`, optional `options` | 0 or 1. Reads only a date and keeps the clock of the value. |
| `parse-time` | `on`, `text`, optional `options` | 0 or 1. Reads only a time and keeps the date of the value. |
| `parse-pattern` | `on`, `pattern`, `text`, optional `captures` | 0 or 1, or a `pattern-error/...` code for an incorrect pattern. With `captures: true`: `{"status": S, "captures": {name: text}}`. |
| `read` | `on`, optional `zone` (`parsed`, `local`, `utc`; default `parsed`), optional `form` | shown date, or `""` without a value. `form: "fields"` gives the field list. `form: "text"` is the default. |
| `error` | `on` | the stored error |
| `clear-error` | `on` | `null` |
| `complete` | `on`, optional `selector` | 1 = the field was in the text, 0 = a default supplied it. Without a selector: all fields. `null` without a value. |
| `source` | `on` | the text of the last successful parse, or `""` |
| `render` | `on`, `pattern` | text |
| `set-field` | `on`, `field`, `value` | 0 or 1 |
| `convert` | `on`, `zone` | 0 or 1 |
| `configure` | `on`, `settings` (object) | `null` |

Actions without a stored value have a record with only `ret`, or `rejected`:

| `do` | Other members | `ret` |
| --- | --- | --- |
| `date-from-text` | `profile` (`value` or `text`), `text`, `options` | `{"value": shown date or null, "error": code, "zone": zone name or null}`. For `text`, `error` is `null`, because the function gives only an empty text for a failure. |
| `date-from-pattern` | `pattern`, `text` | shown date or `""` (the text function for patterns) |
| `prefix` | `profile`: `text`, `shape`, `value`, optional `options` | `{"result": shown date or "", "shape": input after the call}` |
| `reconfigure-text` | `profile`: `text`, `settings` (list of `NAME=VALUE`) | `null`. Changes the settings of the text functions. |

`prefix` reads a date from the start of its input. For `shape` `tokens`, `value` is a list. The
function tries all tokens, joined with blanks, then one token less, and so on. It removes the
tokens that it used. For `plain` (a text) and `held` (a text in a holder that the function could
change) it must use the complete text, and the text does not change.

The options turn off a group of input forms:

| Option | Forms that are off |
| --- | --- |
| `skip-iso` | ISO 8601 forms |
| `skip-common` | usual month, day and year forms |
| `skip-weekday` | a weekday name alone |
| `skip-special` | words such as `now` and `today` |
| `skip-duration` | a duration as a date (`2 days ago`) |
| `skip-holidays` | names of holidays |
| `skip-other` | all other forms (`last day of February 2040`) |

A pattern is a regular expression with percent directives and named groups. The features of the
family `pattern-parsing` list the directives.

Completeness selectors are `m`, `d`, `h`, `mn` and `s`.

## 4. Other families

### 4.1 `arithmetic.session` (family `arithmetic`)

Request: `config`, `holidays` (list of [date, name]), `actions`.

`config` has text values: `language`, `zone`, `now`, `date order` (`month-day`, `day-month`),
`omitted time`, `first weekday` (name), `work week` (`Monday-Friday`), `work hours`
(`09:00-17:00`), `all-day work` (`yes`, `no`), `tomorrow first` (`yes`, `no`; the setting
`NearestPrefersLater`), `maximum attempts` (`RepeatSearchLimit`) and `recurrence range`
(`RepeatRange`). The last two are only in the family `recurrence`.

`do` selects the action. `name` is the name of the value that the action makes or changes.

| `do` | Other members | Record |
| --- | --- | --- |
| `date` | `name`, `text` | date record with `status` |
| `interval` | `name`, optional `text`, optional `args` | interval record with `status`. Without `text`, the interval is empty. |
| `construct` | `name`, `args` ([text, options...]) | interval record. The constructor reads the text. |
| `read_value` | `name` | `value`, `fields`, and `count` = number of fields (0 without a value) |
| `reconfigure` | `name`, `args` ([setting, value]) | interval record |
| `set` | `name`, `args` | interval record with `status` |
| `convert` | `name`, `to` (`exact`, `semi`, `approx`, `estimated`) | interval record |
| `compare` | `left`, `right`, optional `raw_right` | `result`: -1, 0, 1, or `null` when the values cannot be compared |
| `render` | `name`, `patterns` | `list`: one text for each pattern (`null` without a value); `joined`: the texts joined with one blank |
| `calculate` | `left`, `right`, `name`, optional `args`, optional `raw_right` | date record or interval record; `{"kind": "none"}` when there is no result; or `{"rejected": true}` |
| `civil` | `function`, `operands` (two texts), optional `subtract` (`yes`, `no`) | `value`: text |
| `business_check` | `name`, `check_time` | `answer`: `yes`, `no` or `null` |
| `business_move` | `name`, `way` (`next`, `previous`, `nearest`), `args` | date record with `returned`: 0, because the operation gives no value |
| `function` | `profile`: `text`, `function`, `args`, optional `want_status`, optional `shape` | see below |

Date record: `kind` = `date`, `ok`, `status` (0 or 1), `error`, `value` (shown date or `""`).

Interval record: `kind` = `interval`, `ok`, `status`, `error`, `value` and `fields` (field text or
`""`), `input` (the text of the last parse), `type` (`exact`, `semi`, `approx`, `estimated`),
`mode` (`standard`, `business`), and `is`, an object with the flags `standard`, `business`,
`exact`, `semi`, `approx`, `estimated`.

- `raw_right: true` means that `right` is a plain text and not the name of a value.
- `args` of `interval`: a mode (`standard`, `business`), and `nonormalize` or a flag 1.
- `args` of `set`: one record (`{"day": 2, "type": "approx", "nonorm": 1}`), or a field name, a
  value and an optional flag 1 for "do not normalize". Field names are long, short or one letter
  (`y`, `M`, `w`, `d`, `h`, `mn`, `s`). `delta`, `business`, `normal`, `standard` set all fields.
- `args` of `calculate`: a subtraction number (0 = add, 1 = subtract, 2 = subtract in the opposite
  direction) and a mode name (`exact`, `semi`, `approx`, `business`, `bsemi`, `bapprox`).
- `args` of `business_move`: for `next` and `previous` [count, check the time]; for `nearest`
  nothing or [1 = later first, 0 = earlier first].
- `civil` functions use texts and no zone: `add days` (date, count), `add interval` (date-time,
  field text), `add clock` (date-time, `h:m:s`), `combine` (two `h:m:s`), `difference` (two
  date-times; the answer is `h:m:s`).

The one-call functions:

| `function` | `args` | Record |
| --- | --- | --- |
| `calculate` | left text, right text, optional mode | `value` (text or `""`); with `want_status`, `status` is the status text of the function |
| `parse interval` | text, optional type to convert to | `value`. With `shape` `word list` the input is a list of words, and `rest` is the text of the words that are not used. `held text` is as in section 3. |
| `format interval` | text, optional mode, optional decimals, patterns | `list` and `joined` |

### 4.2 `recurrence.session` (family `recurrence`)

`config` and `holidays` are as in 4.1. A recurrence has a frequency, modifiers, an anchor, a lower
bound and an upper bound.

| `do` | Other members | Record |
| --- | --- | --- |
| `create` | `name`, optional `args` ([text]) | state record |
| `derive` | `name`, `date`, `text` | state record with `source` = shown date of the source. Makes the recurrence from a date value; the date does not become the anchor. |
| `frequency` | `name`, `text` | state record with `status` |
| `field` | `name`, `field` (`anchor`, `lower bound`, `upper bound`), `value`, optional `shape`, optional `unmodified` | state record with `status` |
| `modifiers` | `name`, `values` | state record with `status`. A first value `+` appends. |
| `parse` | `name`, `text`, `args` | state record with `status` |
| `read` | `name` | state record |
| `nth` | `name`, `index` | event record |
| `next`, `previous` | `name` | event record |
| `dates` | `name`, `args` ([lower, upper, limits before modifiers]), optional `shape` | `events`: list of shown dates; `error` |
| `function` | `profile`: `text`, `args`, `list` | `list: true`: `events`. `list: false`: `value`, the description text. |

- State record: `recurrence` = `true`, `error`, `frequency`, `modifiers` (lower case, joined with
  commas), `start`, `end`, `anchor`, `effective` (the anchor that is in use). The dates are shown
  dates or `null`.
- Event record: `event` = shown date or `null`, `lookup` = `""` or an error text, `error`. A
  rejected call gives only `{"rejected": true}`.
- `shape` `date value`: the value is given as a parsed date value. `unusable value`: the value is
  given as a date value whose parse failed. Without `shape`, it is a text.
- `unmodified: 1`: compare the limits with the events before the modifiers change them.
- `args` of `parse` are modifiers, anchor, lower bound and upper bound. A text that starts with
  `date:` is given as a parsed date value.

### 4.3 Rendering (family `rendering`)

Common members: `profile` (`value`, `text`), `settings` (list of [name, value]), optional `zone`.

| `op` | Other members | `value` |
| --- | --- | --- |
| `render.date` | `date` (none = no value), `patterns` | `list`: one text for each pattern |
| `render.duration` | `duration`, `patterns` | `status` of the parse, `list`, `stored` = field text |
| `render.duration-function` | `duration`, `args` (optional mode, optional decimals, patterns) | `list` |
| `render.session` | `actions` on one date value | list of plain answers |

Actions of `render.session`: `parse` (`date`) gives a status, `settings` (`settings`) gives `null`,
`render` (`patterns`) gives the list of texts.

### 4.4 Changes to a date value

`date.replace` (family `date-set`). Request:

- `initial`: `{"state": "unset"}`, `{"state": "valid", "text": T}`, or `{"state": "error", "text": T}`
  (parse T, then parse a text that fails)
- `selector`: `date`, `time`, `zone`, `zdate`, a field (`y`, `m`, `d`, `h`, `mn`, `s`), another
  text, or `null`
- `arguments`: typed values `{"type": "number"|"text"|"list", "value": V}` or `{"type": "absent"}`

Value: `status` (0, 1), `error_before`, `error` (after the request), `stored` (compact date or
`""`), `fields`, `local`, `utc` (field lists in the zone of the value, in the local zone and in
UTC; empty without a value), `error_after` (after all readings). The readings occur in this order.

`date.replace-field`: `profile`: `text`, `date` (text), `field`, `value`, optional `flag` (1 = the
time is daylight-saving time). Value: compact date, or `""`. Or rejected.

`date.replace-time` (family `replace-time`): `profile`: `text`, `date`, and `fields` (list of hour,
minute, second) or `text`. Value: compact date, or `""`. Or rejected.

### 4.5 Comparison (family `date-comparison`)

| `op` | Request | `value` |
| --- | --- | --- |
| `date.compare-values` | `left`, `right`: texts to parse (`null` or no member = not set); `other`: `text` or `duration` = compare with such a value | `status` (two parse statuses), `errors` and `errors_after` (two errors before and after the comparison), `result` |
| `date.compare-texts` | `profile`: `text`, `left`, `right` | the result |
| `date.compare-fields` | `left`, `right`: field lists | `result`, `error_before`, `error_after` |
| `duration.compare` | `left`, `right`: texts; `right_business: true` = read the right text in business mode; `other_date: true` = compare with a date value that is not set | `status` (two statuses), `result` |

The result is -1, 0, 1 or `null`.

### 4.6 Fields and texts (family `value-serialization`)

`value.split-fields` and `value.join-fields`: `kind` (`date`, `time`, `hms`, `offset`, `delta`,
`business`), `input` (text, or field list), optional `options` (`{"mode": M}`, `{"type": T}`,
`{"nonorm": 1}`), optional `bare_flag` (1 = do not normalize, given without a name), optional
`settings`. Value: the field list or the text, or `null` for an input that is not valid, or
rejected.

`value.read`: `kind` (`date`, `duration`), optional `text`, `settings`, optional `selector`
(`local`, `gmt`). Value: `status` (`null` without a text), `text` (compact date or field text),
`fields`, `input`, `error`. Or rejected.

### 4.7 Configuration

A configuration file has lines `NAME = VALUE`. Lines that start with `#` are comments. A line
`*NAME` starts a section: `*Conf`, `*Holidays`, `*Events`. `files` in a request is an object: name
to content. Write the files to a private folder and use it as the current folder. The special
member `:unreadable` is a list of names that the program must not be able to read.

A diagnostic is one of these codes: `unknown-setting`, `invalid-setting`, `deprecated-setting`,
`missing-file`, `unreadable-file`, `unknown-section`.

`config.load-and-parse` (family `config-files`). Request: `profile` (`value`, `text`),
`background` (settings to apply first), `files`, `settings`, `text`. Value: `diagnostics`,
`parsed` (shown date of `text`), `later` (diagnostics of that parse), for `value` also
`date_order`, and for a file with a bad line
`"rejected": {"kind": "invalid-configuration-line", "line": L}`.

The other operations are in the family `configuration`:

| `op` | Request | `value` |
| --- | --- | --- |
| `config.apply` | `profile` (settings to apply first), `settings`, `read` (names) | `applied`: `null`, `stored`: list of [name, value], `diagnostics` of `settings` |
| `config.lifecycle` | `profile`, `request` | see below |
| `config.session` | `profile`, `files`, `actions` (lists) | one answer for each action |
| `config.apply-to-kind` | `kind` (`calendar service`, `zone service`, `date value`, `duration value`, `recurrence value`), `settings`, `files`, `read` | exactly `{"diagnostics": [...], "values": [...]}` |
| `config.construct` | `route` | `order`, `source_order` (the setting `NumericDateOrder` of the new item and of its source), `has_calendar`, `has_zones` (1 = the new item can supply that service) |
| `config.text-call` | `files`, `settings` (texts `NAME=VALUE`), `text` | `parsed` (shown date), `status` (0 or 1), `diagnostics` (count) |

The values of `route` in `config.construct` (`changed` and `with settings` = the new item applies
`NumericDateOrder` `non-US`; the source keeps its own setting):

- calendar service: `calendar service from calendar service`, `calendar service copied and changed`,
  `calendar service copied unchanged`
- zone service: `zone service from nothing with settings`, `zone service from calendar service`,
  `zone service copied`, `zone service copied and changed`
- date value: `date value from calendar service`, `date value from zone service`,
  `date value from zone service and changed`, `date value from a date value`,
  `date value with settings`, `date value with a new configuration`,
  `date value with a stray argument` (the argument has no effect)
- duration value: `duration value with settings`, `duration value from a date value`
- recurrence value: `recurrence value with settings`, `recurrence value from a date value`

`config.lifecycle` selects with `request.operation`:

| `operation` | `value` |
| --- | --- |
| `read ordered configuration collection` | `values`, `error`. `names` can have unknown names. |
| `parse then clear error` | `initial` error, `status`, `parse_error`, `cleared` (`null`), `final` error |
| `read value kinds` | for each kind in `value_kinds`: three flags (is a date, a duration, a recurrence) |
| `derive configuration context` | `source` and `derived` (`NumericDateOrder` of each), `derived_is_date` |
| `read calendar context service availability` | for each kind in `value_kinds`: 1 or 0 |

The actions of `config.session` use one context. Each answer has exactly these members:

| Action | Answer |
| --- | --- |
| `["set", name, value]` | `{"diagnostics": [...], "rejected": bool}` |
| `["get", names...]` | `{"values": [...], "diagnostics": []}` |
| `["names"]` | the sorted list of all setting names |
| `["parse", text]` | `{"value": shown date}` or `{"rejected": true}` |
| `["format", date, pattern]` | `{"text": T}` |
| `["value", date]` | `{"text": T}`, the stored form (see `SerializedForm`) |
| `["week", date]` | `{"number": N}`, with the configured first weekday |
| `["is-business-day", date, check time]` | `{"answer": 1 or 0}` |
| `["next-business-day", date, offset]` | `{"value": shown date}` |
| `["nearest-business-day", date]` | `{"value": shown date}` |
| `["holiday", date]` | `{"names": [...]}` |
| `["events", date]` | `{"names": [...]}` |
| `["recurrence", rule, anchor, start, end]` | `{"values": [shown dates], "error": 0 or 1}` |

### 4.8 Values and their services (family `value-lifecycle`)

`value.script` has `actions`. If a `create` action fails, the complete request is rejected.

`create`: `as` (name of the new item), `via`, `kind`, `from` (name of the source, or `null`),
optional `text`, optional `settings`.

| `via` | Meaning |
| --- | --- |
| `constructor` | makes a value of `kind` and parses `text`. With `from`, it uses the configuration of that item. |
| `child` | makes a value of the kind of `from`, with the same configuration |
| `shortcut` | makes a value of `kind` from a value, with the same configuration |
| `independent` | makes a value of the kind of `from` with its own copy of the configuration |
| `service` | gives the service of `from`: `kind` is `calendar-service` or `zone-service` |
| `service-constructor` | makes a service or a value on the service `from` |

`call`: `on`, `call`, `args`. Its record has `value`.

| `call` | `value` |
| --- | --- |
| `kind` | `date`, `duration`, `recurrence` |
| `predicates` | three flags: is a date, a duration, a recurrence |
| `services` | `{"calendar": 1, "zones": 1}` |
| `service-kind` | `calendar-service` or `zone-service` |
| `has-services` | [calendar, zones], 1 or 0 |
| `parse`, `set` | status. The arguments of `set` are a field and a value, or `date` and a field list. |
| `read-serialized` | stored text (compact date, field text) or `""`. Optional selector `local` or `gmt`. |
| `read-fields` | field list or `[]`. Optional selector. |
| `read-error` | the error |
| `clear-error` | argument 1: clears the error and gives `null`. Argument 0: gives the error. |
| `read-input` | the original text |
| `configure` | `null`. Arguments: setting, value. |
| `read-setting`, `read-settings` | one value; a list of values |
| `setting-names` | list of all setting names |
| `set-frequency`, `set-start`, `set-end`, `set-base`, `set-modifiers` | status |
| `frequency`, `start`, `end` | field text; compact date or `null` |
| `frequency-list` | the frequency as a list with one text for each part |
| `base-dates` | [anchor, effective anchor] |
| `modifiers` | list |

### 4.9 Languages (family `languages`)

`language.session`: `settings` and `actions` (lists). Value: `{"results": [...]}`.

| Action | Result |
| --- | --- |
| `["parse", text]` | exactly `{"status": 0 or 1, "value": shown date or "", "error": E}` |
| `["parse-time", text]` | `{"value": shown date}` for a time on the date of the clock, or `{"rejected": 1}` |
| `["duration", text]` | `{"value": field text}` or `{"rejected": 1}` |
| `["frequency", text]` | `{"values": [shown dates in 2040]}` or `{"rejected": 1}` |
| `["format", date, patterns...]` | `{"texts": [...]}` |
| `["setting", name]` | exactly `{"value": V}` |

### 4.10 Navigation (family `navigation`)

`nav.stored`: `initial` (`{}` = no value, `{"text": T}`, or with `then_parse`: a second text that
is parsed after it), `direction` (`next`, `previous`), `args`. Value: `status`, `has_error` (0, 1),
`after`, and for an error `clear_return` (`null`), `cleared_error` (`""`) and `cleared` (the state
after the error is cleared). `after` and `cleared` have `text`, `local` and `utc` (compact dates)
and `fields`.

`nav.text`: `profile`: `text`, `text`, `direction`, `args`. Value: `{"completed": 1, "value": compact
date or ""}`.

`args` for a stored value: weekday number or `null`, inclusion mode, optional clock list. For the
text function, the clock is a list, a text, or three separate arguments. Inclusion mode 0 is
strict, 1 accepts the start itself, 2 accepts the same day only at a different time.

### 4.11 Zone names (family `zone-names`)

`zone-names.session`: `actions`, `trace` (`true` = discovery diagnostics are on; they must not
change the answers). An action has `operation` and `typed arguments`. The answers have exactly the
members in this table.

| `operation` | Arguments | Answer |
| --- | --- | --- |
| `data versions` | none | `{"data": "tzdata2026c", "rules": ...}` |
| `define zone alias` | alias, zone; zone `reset` removes; alias `reset` removes all | `{"kind": "accepted", "status": 0}`, `{"kind": "rejected", "status": 1}` |
| `set abbreviation zone preference` | abbreviation, zones...; or `reset` | `{"kind": "accepted", "result": []}`, `{"kind": "reset accepted", "result": [0]}`, or `{"kind": "rejected", "reason": R, "result": [code, item]}` |
| `set offset zone preference` | offset, optional `std`, `dst`, `stdonly`, `dstonly`, zones...; or `reset` | the same |
| `resolve first matching zone` | criteria in any order: name, abbreviation, offset, `std`..., civil date, offset list | `{"kind": "first matching zone", "value": Z}`, `{"kind": "no matching zone", "value": ""}`, `{"kind": "unrecognized request", "value": null}` |
| `resolve all matching zones` | the same | `{"kind": "matching zones", "values": [...]}`, or as above |
| `discovery methods` | the methods in order (below) | `{"kind": "applied"}` |
| `current zone` | optional 1 = discover again | `{"kind": "current zone", "value": Z}` |
| `set environment` | name, value | `{"kind": "applied"}` |
| `write file` | name, lines... | `{"kind": "applied"}`. Writes to a private folder. |
| `link file` | name, target | `{"kind": "applied"}`. Makes a symbolic link. |
| `restrict file` | name | `{"kind": "applied"}`. The program can then not read the file. |
| `set date setting` | setting, value | `{"kind": "applied"}` |
| `read current instant` | pattern | `{"kind": "current instant", "value": T}` |

Codes for abbreviations: 1 `unknown abbreviation`, 2 `unknown zone`, 3 `zone has not used
abbreviation`. Codes for offsets: 9 `invalid offset`, 1 `offset used by no zone`, 2 `offset has no
zone of that kind`, 3 `unknown zone`, 4 `zone has not used offset`, 5 `zone has not used offset with
that kind`.

Discovery methods and their arguments: `env` (`zone` or `offset`, name
of the variable), `file` (path), `command` (command line), `cmdfield` (command line, field number),
`gmtoff` (offset of the operating system), `tzdata` (path of the local zone file, folder of the
zone files). In paths and commands, `@dir` is the private folder.

### 4.12 Zone periods (families `zone-periods`, `zone-transition-boundaries`)

A period record has `utc_start`, `utc_end`, `wall_start`, `wall_end` (shown dates), `offset`,
`abbreviation` and `dst` (0 or 1). An answer is a list of records. An unknown zone gives `[]`.

| `op` | Request | `value` |
| --- | --- | --- |
| `periods.for-date` | `zone`, `date` (field list), `wall_clock` (the date is a wall time, not UTC), `isdst` | list with 0 or 1 record |
| `periods.all` | `zone`, `year` | all periods that touch the UTC year |
| `periods.list` | `zone`, `start_year`, `end_year`; or `start_year_presence`: `omitted` | all periods that start in those years. Without a start year: from the first period. |
| `periods.copy-check` | `zone`, `year`, `selection` (`beginning`, `intersecting`) | `first`, `second`: lists before and after the caller changes its copy of the first answer |
| `boundary.convert-instant` | `zone`, `utc` | see below |
| `boundary.periods` | `zone`, `year` | `beginning`, `intersecting`: two lists |
| `boundary.wall-period` | `zone`, `wall`, `selector` (0 = standard, 1 = daylight) | list with 0 or 1 record |

`boundary.convert-instant` gives `status`, `local` (shown date), `offset`, `abbreviation`, `dst`;
`period` with the offset, abbreviation and flag from the period lookup; and the same conversion
with a date value: `parse_status`, `parse_error`, `before` (shown date before the conversion),
`convert_status`, `convert_error`, `fields` (list of numbers after it) and `rendered` (pattern
`%Y-%m-%d %H:%M:%S %z %Z`).

### 4.13 Offsets in date text (family `fixed-offsets`)

`offset.parse`: `text`, `preferences` (lists for "set offset zone preference"). Value: `status`,
`error`. For status 0 also `parsed` and `utc` (compact dates), `zone` (name), and `formatted`
(pattern `%Y-%m-%d %H:%M:%S %z %Z`). For status 1 there is no member `parsed`.

### 4.14 Business calendar (family `zones-business`)

`calendar.session`: `interface` (`value`, `text`), `settings`, `holidays` and `events` (lists of
[definition, name]), `actions`. Each record is `{"value": V}` or `{"rejected": true}`. Some
scenarios compare the complete V, so give exactly these members. For a member `error`, only empty
or not empty matters.

| `do` | Other members | V |
| --- | --- | --- |
| `convert` | `at`, `from`, `to`, optional `dst` | `{"status": 0, "result": shown date, "offset": O, "dst": D, "abbreviation": A}`, or `{"status": code}` |
| `convert-with` | `route` (`to-utc`, `from-utc`, `to-local`, `from-local`), `at`, `arguments` (zone, dst), optional `as_text` | the same |
| `convert-text` | `at`, `from`, `to`, optional `raw` (the text function gets the arguments without a change) | shown date or `""` |
| `change-zone` | `at`, `to` | `{"status", "error", "result", "stored"}` |
| `alias` | `name`, `zone` | status |
| `abbrev-preference`, `offset-preference` | `name`, `zone` | the `result` list of 4.11 |
| `resolve` | `name` | zone or `null` |
| `period` | `zone`, `at`, `dst` | `{"offset", "abbreviation", "dst"}` or `null` |
| `period-starts` | `zone`, `year` | list of [UTC start, abbreviation, offset] |
| `discovery` | `methods` | `"applied"` |
| `current-zone` | optional `rediscover` | zone |
| `parse` | `at` | `{"status": S, "result": shown date}` |
| `holiday` | `at` | `{"holiday": bool, "first": name or null, "labels": [...]}` |
| `list-holidays` | `arguments` ([year]), optional `at` (the date value that receives the request) | list of `{"date": shown date, "labels": [...]}` |
| `erase-holidays` | none | any value |
| `working` | `at`, `check_time` | `value`: `{"working": 1 or 0, "parse_status": S, "error": E}`. `text`: `{"working": W}`. For an unreadable date `working` is `null`. |
| `next`, `previous` | `at`, `offset`, `check_time` | shown date or `""` |
| `nearest` | `at`, optional `later` | shown date or `""` |
| `events` | `at`, `span`, `changes`, optional `end`, optional `total` | see below |

Conversion codes: 1 = too many arguments, 2 = unknown source zone, 3 = unknown target zone, 4 = the
date is not valid, or the time does not exist in the source zone.

`events`: `span` is `instant` (at one time), `day` (the complete day) or `interval` (from `at` to
`end`). `changes: false` gives a list of [start, end, name]. `changes: true` gives a list of
[time, [names]], one for each time where the set of active events changes. `total` 1, 2 or 3 gives
an object: name to total duration. 1 counts each event separately, 2 counts each combination of
names joined with `+`, and all other numbers give `[]`.

### 4.15 Mixed scripts (family `scripted-cases`)

`script.run`: `zone` (local zone or `null`), `actions`. Each record is `{"reply": R}` or
`{"rejected": true}`. The numeric date order of this family is day before month.

General actions: `{"do": "new", "on": name, "kind": "date"|"duration"|"recurrence"}`,
`{"do": "define", "text": T}` (load T as a configuration file with holidays and events) and
`{"do": "functions"}` (prepare the one-call functions) give the reply `null`.

All other actions have `on` and `args`. `on` is the name of a value, or `root` for the context, or
`functions` for the one-call functions. An argument `{"value": name}` is the value with that name.
`{"nothing": true}` is an output place that the caller does not supply.

| `on` | `do` | `args` | Reply |
| --- | --- | --- | --- |
| each value | `parse` | text, options | status |
| | `value` | | shown date or `null` |
| | `error` | | error text |
| | `configure` | setting, value | `"done"` |
| | `setting` | name | value |
| | `format` | patterns | list of texts, or `null` without patterns |
| date | `parse-time` | text, options | status |
| | `parse-format` | pattern, text | status, or a `pattern-error/...` code |
| | `replace` | selector, value | status |
| | `add` | duration, 2 | [shown date or `null`, error] |
| | `difference` | date, optional subtraction number, optional mode | [field text, error] |
| | `events` | optional date value or flag, optional `dates` | list as in 4.14; with `dates` [time, names...] |
| duration | `amount` | | field text |
| | `assign` | field and value, or one record | status |
| | `sum` | duration | [field text, error] |
| recurrence | `frequency`, `modifiers`, `base`, `range-start`, `range-end` | text or value | status |
| | `occurrences` | start, end, optional 1 = limits before modifiers | list of shown dates |
| | `occurrence-ends` | start, end | [count, first, last] |
| | `occurrence` | index | [shown date or `null`, 0 or error] |
| | `following`, `preceding` | | the same |
| `root` | `split`, `join` | kind, input, optional flag | as in 4.6; `null` = not valid |
| | `calendar-setting`, `zone-setting`, `setting` | name | value or `""` |
| | `zone-convert` | date (list or compact text), from, to | [0, field list, abbreviation] or [code] |
| | `zone-lookup` | criteria | zone or `null` |
| | `zone-methods` | methods | the zone that is found |
| | `year-periods` | zone, year, optional end year | list of `wall start offset abbreviation` |
| | `period-at` | field list, zone, 1 = wall time | `offset abbreviation` |
| `functions` | `parse-text` | arguments of the date function | shown date or `""` |
| | `compare` | two texts | -1, 0, 1 |
| | `difference` | two texts, optional error place, optional mode | text or `""` |
| | `change-zone` | text, from, to | text or `""` |
| | `duration-format` | duration, mode, decimals, patterns | list |
| | `recurrence` | frequency, anchor, start, end, modifiers | description text or `""` |
| | `event-list` | start, optional end, form | form 0: a flat list of time, [names], time, [names], ...; forms 1 and 2: name to total duration; `[]` for a failure |

### 4.16 Text sessions (families `edge-parsing`, `edge-format`, `edge-config`, `edge-language`)

`text.session`: `settings` (list of `[name, value]`, names of section 1.5, applied in order to one
new context), `actions` (list of `[verb, argument...]`), optional `limit` (seconds for the whole
session). The value is `{"results": [record, ...]}`, one record for each action. If the limit ends
first, each record is `{"accepted": false, "reason": "time-limit"}`.

A session has one *kept* date value. All `kept-` verbs use it. All other verbs use a new value.

A *read record* is `{"accepted": true, "value": V, "universal": U, "zone": abbreviation}` with
shown dates, or `{"accepted": false, "reason": R}`. `R` is one of `empty`, `wrong-weekday`,
`weekday-not-allowed`, `two-times`, `offset-too-large`, `unknown-zone`, `invalid-in-zone`,
`invalid-date`, `unrecognized`, or `failure` for an internal failure (never a wanted result).

| Verb | Arguments | Record |
| --- | --- | --- |
| `read` | text, option words | read record |
| `read-bytes` | hexadecimal bytes of the input | read record |
| `read-time`, `read-date` | base date text, text, option words | read record: only the time, or only the date, of the base changes |
| `read-pattern` | pattern, text | read record |
| `kept-read`, `kept-read-time`, `kept-read-date` | text, option words | read record |
| `kept-read-pattern` | pattern, text | read record |
| `kept-value` | | `{"value": shown date or null}` |
| `write`, `write-bytes` | date text, patterns | `{"texts": [...]}`; `write-bytes` gives each text as hexadecimal bytes in the output encoding |
| `duration` | text, option words | `{"accepted": true, "value": field text, "kind": "standard"|"business"}` or `{"accepted": false}` |
| `duration-write` | duration text, patterns | `{"texts": [...]}` |
| `repeat` | recurrence text, base, start, end | `{"accepted": true, "values": [shown dates]}` or `{"accepted": false}` |
| `shift` | date text, duration text | read record of the sum |
| `between` | date text, date text, mode | `{"value": field text}` |
| `working` | date text, 1 = with the clock | `{"value": true|false}` |
| `set` | setting, value | `{"accepted": true}`, or `false` when the setting reports a diagnostic |
| `get` | setting | `{"value": V}` |
| `load` | the lines of a configuration file | `{"accepted": true}`, or `false` when a line gives a diagnostic |

A verb that cannot give a record for any other reason gives `{"accepted": false, "reason": "failure"}`.

In the scenario cells, `{U+00A0}` is that character, `{200 x ab}` is `ab` 200 times and
`{nothing}` is empty text. The step files do this before they make the request.

### 4.17 Sessions over named values (families `edge-calendar`, `edge-zones`, `edge-arithmetic`, `edge-recurrence`, `edge-business`)

`edge.session`: `settings` (list of `[name, value]` with the names below), `holidays` and `events`
(lists of `[date or recurrence, name]`, the lines of the two configuration sections), `actions`
(list of objects with the member `do`). The value is a list with one record for each action:
`{"value": V}` or `{"rejected": "reason"}`. The reason text is free. An action that does not end
is rejected. The sentences of the scenarios are in `spec/support/edge_cz.py`.

The context is the context of section 1.4 with no holidays and no events. Setting names here:
`first weekday` (a weekday name or number), `week-one rule`, `work week` (`Monday-Friday`),
`work hours` (`09:00-17:00`), `all-day work`, `prefer later day` (`yes`/`no`), `recurrence range`,
`maximum attempts`, `number order` (`month-day` or `day-month`), `omitted time`, `clock`
(`2040-02-28 10:20:30 Etc/UTC`), `forget holidays`, `forget events`.

`name`, `other`, `interval` and `into` are names of values. A civil date is `Y-M-D[ h:m:s]`.
"Shown" below is the shown date of section 1.2; an interval is its field text.

| `do` | Members | Value |
| --- | --- | --- |
| `weekday`, `ordinal`, `day number`, `valid date` | `date` | weekday name; day of the year; day number; `yes`/`no` |
| `ordinal date` | `year`, `day` (can have a fraction) | shown |
| `numbered day` | `number` | shown (date only) |
| `nth weekday` | `year`, `month` (0 = the year), `weekday`, `occurrence` | shown (date only) |
| `weeks in year`, `week of`, `week start` | `year` / `date` / `year`, `week` | count; `Y week N`; shown (date only) |
| `days in month` | `year`, `month` | count |
| `read` | `name`, `text` | shown |
| `show` | `name`, `as` (`own`, `local`, `universal`) | shown |
| `describe` | `name` | `shown abbreviation offset`, offset as `+hh:mm:ss` |
| `usable` | `name` | `yes`/`no` |
| `change zone` | `name`, `zone` | shown |
| `update` | `name`, `field` (`year`, `month`, `day`, `hour`, `minute`, `second`, `zone`, `time`, `date`, `zone and date`), `values`, optional `daylight` (`yes`/`no`) | shown |
| `seek` | `name`, `direction` (`forward`, `back`), `rule` (`strict`, `inclusive`, `by time`), optional `weekday`, optional `time` (list, `null` = open field) | shown |
| `compare` | `name`, `other` | `earlier`, `equal`, `later` |
| `epoch seconds` / `from epoch` | `name` / `name`, `seconds` | number / shown |
| `zone name` | `hints` | zone name |
| `convert` | `at`, `from`, `to`, optional `daylight` | `shown abbreviation +hh:mm` |
| `period` | `zone`, `at`, `clock` (`wall`, `universal`), optional `daylight` | `abbreviation +hh:mm daylight yes|no` |
| `changes` | `zone`, `year` | list of `shown-universal abbreviation +hh:mm` |
| `interval` | `name`, `text`, `plain` (1 = keep as written) | field text |
| `interval kind` | `name` | `standard|business exact|semi|approx|estimated` |
| `show interval`, `change interval kind` | `name` (`kind`) | field text |
| `combine intervals`, `compare intervals` | `name`, `other`, `how` (`add`, `subtract`) | field text; `less`, `equal`, `greater` |
| `render interval` | `name`, `pattern` | text |
| `move` | `name`, `interval`, `how` (`add`, `subtract`, `inverse`), `into`, optional `zoned` | shown, with the abbreviation if `zoned` |
| `difference` | `name`, `other`, `mode`, `how`, optional `into` | field text |
| `working` | `name`, `clock` | `yes`/`no` |
| `step workdays` | `name`, `direction`, `count`, `clock` | shown |
| `nearest workday` | `name`, optional `prefer` (`earlier`, `later`) | shown |
| `holiday names` / `holidays of` | `name` / `year` | list of names; list of `date name+name` |
| `events`, `event changes` | `name`, `scope` (`instant`, `day`, `span`), optional `other` | list of `start to end name`; list of `time name+name` (`-` for none) |
| `recurrence` | `name`, `rule`, optional `adjust`, `anchor`, `from`, `to`, `early` | the normalized rule text |
| `change recurrence` | `name`, `part` (`rule`, `adjust`, `from`, `to`, `anchor`), `value` | `accepted` |
| `occurrences` | `name`, optional `from`, `to`, `early` | list of shown dates, `absent` for a place without a date |
| `occurrence`, `following`, `preceding` | `name` (`number`) | shown or `null` |
| `configure` | optional `name`, `settings` | `accepted` |
| `define` | `holidays`, `events` | `accepted` |

Shown dates have the time of day; where the table says "date only" the text is `YYYY-MM-DD`.

### 4.18 More reading cases (family `reading-more`)

`script.run`, as in section 4.15.
