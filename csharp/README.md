# Ricemath.Datelogic

`Ricemath.Datelogic` is a C# library for date logic. It reads dates written in many forms and
languages, adds and subtracts intervals, finds the weekday of a date, counts business days, and
lists dates that repeat. It uses the C library of ricemath-datelogic through `LibraryImport`. The
library has no other dependency. It is for .NET 10 or newer. Nullable reference types are on.

## Install from the source folder

You need the .NET 10 SDK and a Rust toolchain. Run these commands in the repository.

```sh
cargo build --release -p ricemath-datelogic-capi
dotnet build csharp/src -c Release
```

The build copies the C library from `target/release` to the output folder. To use another folder,
add `-p:DatelogicNativeDir=<folder>`. On macOS the C library is `libricemath_datelogic_capi.dylib`.
On Windows it is `ricemath_datelogic_capi.dll`. To use the assembly in your project, add this line
to the project file of your project:

```xml
<ProjectReference Include="path/to/csharp/src/Ricemath.Datelogic.csproj" />
```

## Example

```csharp
using System;
using Ricemath.Datelogic;

var today = new DateTimeOffset(2040, 2, 29, 12, 0, 0, TimeSpan.Zero);
using var settings = new Settings(language: "en");
DateTimeValue date = Datelogic.ParseParseDateText(settings, "March 7 2040", today);
Console.WriteLine(date.ToDateTimeOffset().ToString("u"));
Console.WriteLine(Datelogic.ArithmeticAddInterval(date, new DifferenceValue(Months: 1), 2, 0).ToDateTimeOffset().ToString("u"));
Console.WriteLine(Datelogic.ArithmeticAddInterval(date, TimeSpan.FromDays(30), 0, 0).ToDateTimeOffset().ToString("u"));
Console.WriteLine(Datelogic.CalendarWeekday(2040, 2, 29));
try
{
    Datelogic.CalendarDaysInMonth(2040, 13);
}
catch (DatelogicException error)
{
    Console.WriteLine($"{error.Kind} {error.Argument ?? "none"} {error.Reason}");
}
```

## Output

```text
2040-03-07 00:00:00Z
2040-04-07 00:00:00Z
2040-04-06 00:00:00Z
3
error none set/invalid-arguments
```

## Values

- A date-time is the record struct `DateTimeValue`. It has year, month, day, hour, minute, second,
  offset in seconds and a zone index. A `DateTimeOffset` or a `DateOnly` goes in without a cast.
  Use `ToDateTimeOffset()`, `TryToDateTimeOffset(out value)` and `ToDateOnly()` to convert back.
  A value with a part of a second is not valid: the library works in whole seconds.
- An interval is the record struct `DifferenceValue` with years, months, weeks, days, hours,
  minutes and seconds. A `TimeSpan` of whole seconds, not negative, goes in without a cast.
  `ToTimeSpan()` works when the years and the months are 0. To subtract, use the argument `subtract`.
- A function that needs the present time has the optional argument `now` or `today`. When you
  leave it out, the library reads the clock of the system, in UTC with whole seconds. Give the
  argument when you need the same result at each run.
- The argument `subtract` is 0 to add and 1 to subtract. The argument `kind` of an interval is a
  number: 0 exact, 1 semi, 2 approximate, 3 estimated.
- A function with more than one output gives a record struct, named as the method with the
  suffix `Result`.

## Settings

`new Settings(language, usOrder, holidays, workingDay)` makes the settings. Each argument is
optional. `language` is a language name, for example `"de"`. `usOrder` is `true` for month before
day in a number date. `holidays` is a dictionary from `DateOnly` to the name of the holiday.
`workingDay` is a pair of `TimeOnly` values. Use the object in a `using` statement, or call
`Dispose()`. The classes `Recurrence`, `DateValue` and `BusinessCalendar` work the same way: each
one frees its C handle with `Dispose()`. A call with a handle that you freed gives the error kind
`closed`. Many threads can use the same handle at the same time while no thread changes it or
frees it.

## Errors

A call that the library rejects throws `DatelogicException`. It has three members:

- `Kind`: `error` when the library gives a typed error, `invalid-argument` when the value cannot go
  to the library, and also `null-pointer`, `invalid-utf8`, `buffer-too-small`, `panic` and
  `closed` (a handle that you freed).
- `Argument`: the name of the argument that caused the error, or `null` when no one argument did.
- `Reason`: the code of the typed error, for example `parse/empty`, or a short word.

The process does not stop. You can catch the error and call the next function.

## Functions

Each function is a static method of the class `Datelogic`. Its name is the name of its C function
without the prefix `rm_datelogic_`, in Pascal case. Each line shows the result, the name and the
inputs.

<!-- functions:start -->
- `bool CalendarIsLeapYear(long year)`
- `long CalendarDaysInYear(long year)`
- `long CalendarDaysInMonth(long year, long month)`
- `long CalendarDayNumber(long year, long month, long day)`
- `DateTimeValue CalendarDateOfDayNumber(long number)`
- `uint[] CalendarDaysInAllMonths(long year)`
- `long CalendarExpandShortYear(long twoDigits, long currentYear)`
- `CalendarDateOfOrdinalResult CalendarDateOfOrdinal(long year, long ordinal)`
- `CalendarNthWeekdayResult CalendarNthWeekday(long year, long n, long weekdayNumber, long month)`
- `long CalendarWeekday(long year, long month, long day)`
- `long CalendarEpochSeconds(DateTimeValue @value)`
- `DateTimeValue CalendarCivilFromEpoch(long seconds)`
- `bool CalendarIsValidDateTime(DateTimeValue @value)`
- `bool CalendarIsValidClock(long hour, long minute, long second)`
- `long CalendarDayOfYear(long year, long month, long day)`
- `int CompareCompareFields(long[] left, long[] right)`
- `long WeekWeeksInYear(int firstWeekday, int ruleKind, int ruleN, long year)`
- `WeekWeekPairResult WeekWeekPair(int firstWeekday, int ruleKind, int ruleN, long year, long month, long day)`
- `DateTimeValue WeekWeekStart(int firstWeekday, int ruleKind, int ruleN, long weekYear, long week)`
- `DateTimeValue ArithmeticAddFields(DateTimeValue @value, DifferenceValue difference, int subtract)`
- `DateTimeValue InstantParseShownUtc(string text)`
- `string InstantFormatShownUtc(DateTimeValue @value)`
- `Settings SettingsContextNew()`
- `void SettingsContextFree(Settings handle)`
- `void SettingsSetLanguage(Settings handle, string text)`
- `void SettingsSetDateOrder(Settings handle, int usOrder)`
- `void SettingsContextAddHoliday(Settings handle, string date, string name)`
- `void SettingsSetWorkingDay(Settings handle, int startSeconds, int endSeconds)`
- `DateTimeValue ParseParseDateText(Settings handle, string text, DateTimeValue? today = null)`
- `string FormatRender(Settings handle, DateTimeValue @value, string pattern)`
- `DateTimeValue WorkingStep(Settings handle, DateTimeValue @value, long days, int backward)`
- `Recurrence RecurrenceRecurrenceNew()`
- `void RecurrenceRecurrenceFree(Recurrence handle)`
- `void RecurrenceRecurrenceSetFrequency(Recurrence handle, Settings settings, string text, DateTimeValue? now = null)`
- `void RecurrenceSetAnchor(Recurrence handle, DateTimeValue @value)`
- `void RecurrenceSetLower(Recurrence handle, DateTimeValue @value)`
- `void RecurrenceSetUpper(Recurrence handle, DateTimeValue @value)`
- `DateTimeValue[] RecurrenceRecurrenceDates(Recurrence handle, Settings settings, DateTimeValue low, DateTimeValue high, DateTimeValue? now = null)`
- `bool WorkingIsWorkingTime(Settings handle, DateTimeValue @value)`
- `DateTimeValue WorkingNearest(Settings handle, DateTimeValue @value, int later)`
- `DateTimeValue BusinessArithAddBusinessIn(Settings handle, DateTimeValue @value, DifferenceValue difference, int kind, int subtract, long dayStart, long daySeconds, long weekDays)`
- `DateTimeValue BusinessArithInvertBusinessIn(Settings handle, DateTimeValue @value, DifferenceValue difference, int kind, long dayStart, long daySeconds, long weekDays)`
- `DateTimeValue EdgeCalendarCivilFields(string text)`
- `string EdgeCalendarWeekdayName(long number)`
- `long EdgeCalendarWeekdayNumber(string name)`
- `string EdgeCalendarShown(DateTimeValue @value, int withClock)`
- `EdgeCalendarOrdinalDateResult EdgeCalendarOrdinalDate(long year, double day)`
- `EdgeCalendarNumberedDayResult EdgeCalendarNumberedDay(long number)`
- `EdgeCalendarNumberedWeekdayResult EdgeCalendarNumberedWeekday(long year, long month, long weekday, long occurrence)`
- `string EdgeCalendarWeekText(int firstWeekday, int ruleKind, int ruleN, DateTimeValue @value)`
- `DateTimeValue EdgeCalendarWeekStartFields(int firstWeekday, int ruleKind, int ruleN, long year, long week)`
- `WeekWeekoneruleParseResult WeekWeekoneruleParse(string text)`
- `long WeekWeekrulesWeekYearStartNumber(int firstWeekday, int ruleKind, int ruleN, long year)`
- `DateTimeValue WeekWeekrulesWeekYearStart(int firstWeekday, int ruleKind, int ruleN, long year)`
- `long WeekWeekrulesWeekInCalendarYear(int firstWeekday, int ruleKind, int ruleN, long year, long month, long day)`
- `DateTimeValue ArithmeticAddInterval(DateTimeValue @value, DifferenceValue difference, int kind, int subtract)`
- `DateTimeValue ArithmeticInvertInterval(DateTimeValue @value, DifferenceValue difference, int kind)`
- `DateTimeValue ArithmeticAddBusiness(DateTimeValue @value, DifferenceValue difference, int kind, int subtract, long dayStart, long daySeconds, long weekDays)`
- `DateTimeValue ArithmeticInvertBusiness(DateTimeValue @value, DifferenceValue difference, int kind, long dayStart, long daySeconds, long weekDays)`
- `int ArithmeticCalcmodeFromName(string name)`
- `ArithmeticDifferenceResult ArithmeticDifference(DateTimeValue @from, DateTimeValue @to, int calcMode, long dayStart, long daySeconds, long weekDays)`
- `void ArithmeticCheckSize(DifferenceValue difference, int kind)`
- `bool ArithmeticRangeInterrupts(DifferenceValue difference, int kind, int subtract)`
- `string ArithmeticCivil(string @function, string left, string right, int subtract)`
- `int CompareCompareDurations(DifferenceValue left, DifferenceValue right, int mode, int kind, long daySeconds, long weekDays)`
- `int CompareCompareTexts(string left, string right, Settings settings)`
- `int IntervalCalcFromName(string name)`
- `string IntervalModeName(int mode)`
- `string IntervalKindName(int kind)`
- `int IntervalKindFromName(string name)`
- `string IntervalIntervalFieldText(DifferenceValue difference, int mode, int kind)`
- `string IntervalIntervalText(DifferenceValue difference, int mode, int kind)`
- `string IntervalIntervalTextCarry(DifferenceValue difference, int mode, int kind)`
- `DifferenceValue IntervalIntervalNormalized(DifferenceValue difference, int mode, int kind, long daySeconds, long weekDays)`
- `long IntervalIntervalLengthSeconds(DifferenceValue difference, int mode, int kind, long daySeconds, long weekDays)`
- `IntervalIntervalConvertResult IntervalIntervalConvert(DifferenceValue difference, int mode, int kind, int toKind, long daySeconds, long weekDays)`
- `DifferenceValue IntervalIntervalCombine(DifferenceValue left, DifferenceValue right, int mode, int kind, int subtract, int normalize, long daySeconds, long weekDays)`
- `int IntervalIntervalCompare(DifferenceValue left, DifferenceValue right, int mode, int kind, long daySeconds, long weekDays)`
- `string IntervalIntervalRender(DifferenceValue difference, int mode, int kind, string pattern, long daySeconds, long weekDays)`
- `string IntervalIntervalRenderWith(DifferenceValue difference, int mode, int kind, string pattern, long daySeconds, long weekDays, int calc, ulong decimals)`
- `IntervalIntervalParseResult IntervalIntervalParse(string text, string modeWord, int noNormalize, int kind, long daySeconds, long weekDays)`
- `IntervalIntervalParseWordsResult IntervalIntervalParseWords(string text, string modeWord, int noNormalize, int kind, long daySeconds, long weekDays, Settings settings)`
- `DateValue DateSetDatevalueFromCivil(string zone, DateTimeValue fields, int preferDst)`
- `DateValue DateSetDatevalueFromUtc(string zone, long utc)`
- `DateValue DateSetDatevalueInZone(DateValue handle, string zone)`
- `DateValue DateSetDatevalueWithField(DateValue handle, string field, long @value, int hasFlag, long flag)`
- `DateValue DateSetDatevalueWithFieldText(DateValue handle, string field, long @value, int hasFlag, long flag)`
- `void DateSetDatevalueFree(DateValue handle)`
- `string DateSetDatevalueZone(DateValue handle)`
- `string DateSetDatevalueCompact(DateValue handle)`
- `DateTimeValue DateSetDatevalueFields(DateValue handle)`
- `DateTimeValue DateSetDatevalueUtcFields(DateValue handle)`
- `long DateSetDatevalueEpochSeconds(DateValue handle)`
- `DateTimeValue DateSetDatevalueFieldsIn(DateValue handle, string zone)`
- `BusinessCalendar BusinessCalendarNew(Settings settings, DateTimeValue? now = null)`
- `void BusinessCalendarFree(BusinessCalendar handle)`
- `BusinessCalendarHoursResult BusinessCalendarHours(BusinessCalendar handle)`
- `long BusinessCalendarLen(BusinessCalendar handle)`
- `bool BusinessCalendarIsEmpty(BusinessCalendar handle)`
- `string BusinessCalendarList(BusinessCalendar handle, long year)`
- `string BusinessCalendarLabelsOn(BusinessCalendar handle, DateTimeValue @value)`
- `bool BusinessCalendarIsWorkingDay(BusinessCalendar handle, DateTimeValue @value)`
- `bool BusinessCalendarIsWorkingMoment(BusinessCalendar handle, DateTimeValue @value, int checkTime)`
- `DateTimeValue BusinessCalendarNext(BusinessCalendar handle, DateTimeValue @value, uint offset, int checkTime)`
- `DateTimeValue BusinessCalendarPrevious(BusinessCalendar handle, DateTimeValue @value, uint offset, int checkTime)`
- `DateTimeValue BusinessCalendarNearest(BusinessCalendar handle, DateTimeValue @value, int later)`
- `int ErrorErrorFromCode(string code)`
- `bool EncodingIsKnown(string name)`
- `string EncodingDecode(string name, string bytes)`
- `string EncodingAutoCandidates(string language)`
- `long LanguageWordtableMonthOf(string language, string word)`
- `long LanguageWordtableWeekdayOf(string language, string word)`
- `string LanguageWordtableOrdinal(string language, long number)`
- `string LanguageWordtableToEnglish(string language, string text, int names)`
- `long NavigationWeekdayFromText(string language, string text)`
- `long NavigationUtcSeconds(string zone, DateTimeValue local)`
- `int[] SuppliedDateTextFlags(string text)`
- `int[] SuppliedTimeTextFlags(string text)`
- `long ParseShortYear(long twoDigits, int ruleKind, int ruleN, long currentYear)`
- `DateTimeValue ParseParseIsoDate(string text, int ruleKind, int ruleN, DateTimeValue? today = null)`
- `long[] ParseTextReadTimeText(string text)`
- `PatternParseWithPatternResult PatternParseWithPattern(Settings handle, string pattern, string text)`
- `string RecurrenceRecurrenceFrequencyText(Recurrence handle)`
- `string RecurrenceRecurrenceDescribe(Recurrence handle)`
- `string RecurrenceRecurrenceModifierText(Recurrence handle)`
- `RecurrenceRecurrenceNthResult RecurrenceRecurrenceNth(Recurrence handle, Settings settings, long n, DateTimeValue? now = null)`
- `void RecurrenceFrequencyParse(string text)`
- `string RecurrenceFrequencyText(string text)`
- `bool RecurrenceFrequencyIsFixedDate(string text)`
- `string RecurrenceShown(DateTimeValue @value)`
- `string SettingsContextGet(Settings handle, string name)`
- `int SettingsContextFirstWeekday(Settings handle)`
- `bool SettingsContextUsOrder(Settings handle)`
- `bool SettingsContextAllHours(Settings handle)`
- `bool SettingsContextNearestPrefersLater(Settings handle)`
- `long ZoneEventsSecondsOf(DateTimeValue @value)`
- `DateTimeValue ZoneEventsFieldsFrom(long seconds)`
- `string TextSessionShown(DateTimeValue @value)`
<!-- functions:end -->

These functions of the Rust crate are not in the library:

<!-- unavailable:start -->
- `interval::Schedule::new`: a schedule is the two numbers `day_seconds` and `week_days` in each C function; the function checks them
- `interval::Schedule::standard_week`: the schedule 28800 and 5 is two plain numbers in the C call
- `interval::Schedule::day_seconds`: a schedule is two plain numbers; the caller has them
- `interval::Schedule::week_days`: a schedule is two plain numbers; the caller has them
- `interval::Interval::zero`: an interval is the plain struct `rm_datelogic_difference`; the zero struct is the zero interval
- `interval::Interval::new`: the struct with mode and type is the interval; every C function checks it
- `interval::Interval::fields`: the fields are the members of the struct
- `interval::Interval::mode`: the mode is an argument of each C function
- `interval::Interval::kind`: the type is an argument of each C function
- `interval::Interval::with_default_kind`: the C caller gives the type; `rm_datelogic_interval_interval_parse` gives the default type
- `interval::Interval::with_fields`: the caller writes the members of the struct
- `interval::Interval::change`: takes a list of Rust enum entries; the C caller sets the struct members and calls `rm_datelogic_interval_interval_normalized`
- `date_set::DateValue::from_parsed`: `Parsed` has no C form; a C program calls `rm_datelogic_parse_parse_date_text`, then `rm_datelogic_date_set_datevalue_from_civil` with the fields and the zone
- `date_set::replace`: takes a borrowed `Current` and a tree of `SetArg` enums, which have no C form; `rm_datelogic_date_set_datevalue_with_field` and `_with_field_text` cover the change of one field
- `week::WeekRules::new`: a week configuration is the three numbers `first_weekday`, `rule_kind`, `rule_n` in each C function, which checks them
- `week::WeekRules::first_weekday`: the number is an argument of each C function
- `week::WeekRules::rule`: the rule is an argument of each C function
- `week::WeekRules::with_first_weekday`: the caller changes the number `first_weekday`
- `working::Hours::from_context`: the C functions of working time build the hours from the settings handle inside
- `format::Moment::from_parsed`: `Moment` is an inner Rust value; `rm_datelogic_format_render` takes the date-time struct
- `language::OrdinalStyle::text`: the ordinal style is inside the word table; `rm_datelogic_language_wordtable_ordinal` writes the text
- `language::WordTable::english`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::selected`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::for_language`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::french`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::relative_day`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::phrases_to_english`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::english_names`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::words_to_english`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `language::WordTable::to_english_phrase`: a word table is chosen by the language name in each C language function; this call returns or takes a Rust table, or another C function covers it
- `navigation::read_source`: takes a `Source`, a `Context` with a `WordTable`, or a Rust enum; the C program uses `rm_datelogic_navigation_utc_seconds` and the date_set functions
- `navigation::navigate`: takes a `Source`, a `Context` with a `WordTable`, or a Rust enum; the C program uses `rm_datelogic_navigation_utc_seconds` and the date_set functions
- `offset_text::OffsetParsed::offset_text`: takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions
- `offset_text::OffsetParsed::formatted`: takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions
- `offset_text::parse_offset_datetime`: takes `ZoneNames` or returns `OffsetParsed`, inner Rust values; the text of a zone offset is covered by the date_set and zone functions
- `one_call::read_interval`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::convert_named`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::read_interval_words`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::date_mode`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::check_interval_mode`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `one_call::check_operand`: takes a borrowed `Schedule`, an `Interval` with `Option` text or a slice of words, which a C program cannot build; the interval functions take the plain structs
- `parse::parse_iso_date_with`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `parse::parse_date_text_with`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `parse_text::Options::skip`: mutates a Rust `Options` object, which has no C form
- `parse_text::parse_instant`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `parse_text::replace_time`: takes a Rust `Options`, `Parsed` or `ShortYearRule` with `WeekRules` objects, which have no C form; `rm_datelogic_parse_parse_date_text` and `rm_datelogic_parse_parse_iso_date` cover the text
- `partial::Stored::from_parsed`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::civil`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::with_field`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::converted`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::utc_fields`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::local_fields`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::Stored::zone_label`: `Stored` is an inner Rust value with a borrowed zone label; the C program keeps the date-time struct and the zone name and calls the date_set functions
- `partial::parse_date_only`: takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions
- `partial::parse_time_only`: takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions
- `partial::parse_prefix`: takes `Stored`, a Rust `Options` and an `Option` list of tokens; a C program calls `rm_datelogic_parse_parse_date_text` and the date_set functions
- `serialized::FieldKind::from_name`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::BusinessDay::from_context`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::split_fields`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::date_text`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::join_fields`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::read_date`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `serialized::read_duration`: works on the `Context` settings, `SerializedForm` or the reading structs of the sheet add-in, which have no C form; `rm_datelogic_parse_parse_date_text` and the interval parse cover the text
- `supplied::parse_pattern`: takes the Rust `Options` and the `Parsed` result; a C program calls `rm_datelogic_pattern_parse_with_pattern`
- `config::read_from_disk`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::new`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::set_zone_service`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::names`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::context`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::context_mut`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::set`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::load_text`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::search_limit`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::get_text`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `config::Config::get_typed`: the configuration object takes a Rust `Reader`, `Report` or a borrowed `Context`; a C program uses the settings handle and its setters
- `events::EventSet::new`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::len`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::is_empty`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::events`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::at_instant`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::states`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `events::EventSet::totals`: an event set takes the Rust `WordTable` and `Env` and returns Rust `Event` and `State` lists or a map; a C program uses the settings events with the recurrence functions
- `lifecycle::Kind::name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Kind::from_name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ItemKind::from_name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Via::from_name`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::create`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::item_kind`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::as_value`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::as_value_mut`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::services`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::add_holiday`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::configure`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::setting`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::Item::setting_names`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::kind`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::predicates`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::input`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::error`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::take_error`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_field`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_date`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse_time`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse_date_only`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::change_zone`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::serialized`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::fields`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::configure`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_frequency`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_date_field`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::store_error_code`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::parse_pattern`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_date_value`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::civil`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::read_civil`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::occurrences`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::occurrence`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::occurrence_step`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::set_modifiers`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::recurrence_date`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `lifecycle::ValueItem::modifier_list`: the item lifecycle works on Rust enums, `Item` and `ValueItem` objects with borrowed or mutable inner references; a C program uses the settings and recurrence handles and the date_set functions
- `recurrence::parse_words`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::error`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::clear_error`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::field`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::effective_anchor`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_frequency_words`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::parse`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::parse_serialized`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::parse_arguments`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::from_function_arguments`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_field`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_limit_before_modifiers`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::set_modifiers`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `recurrence::Recurrence::step`: takes a Rust `Env`, `WordTable`, `Reader`, `Arg` list or `Field` and `Result<Civil>` values, or returns a borrowed Rust value; `rm_datelogic_recurrence_set_anchor`, `_set_lower`, `_set_upper`, `_recurrence_set_frequency` and `_recurrence_dates` cover the use
- `settings::Context::fixed`: the settings handle is made by `rm_datelogic_settings_context_new`; the C handle has the fixed defaults
- `settings::Context::set`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::keep_clock`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::use_system_clock`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::add_event`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::holidays`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::events`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::clock`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::zone`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::business_week`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::business_day`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::week_one_rule`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::month_year_order`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `settings::Context::short_year_rule`: returns a borrowed or inner Rust value (`Clock`, slice, tuple or enum) or takes a Rust `Clock`; `rm_datelogic_settings_context_get` writes the setting as text and the setters take plain values
- `zone_events::load`: takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions
- `zone_events::active_at`: takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions
- `zone_events::changes`: takes or returns Rust `Event` lists with the `Context` and `WordTable`; `rm_datelogic_zone_events_seconds_of` and `_fields_from` cover the plain conversions
- `text_session::TextSession::new`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::set`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::load`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::get`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read_pattern`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read_onto`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_read`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_read_pattern`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_read_onto`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::kept_value`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::write`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::duration`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::duration_write`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::read_bytes`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
- `text_session::TextSession::repeat`: the text session takes a Rust closure for files or returns Rust `Read` and `Value` objects; the C parse, format and interval functions cover the text work
<!-- unavailable:end -->

## Release notes

- 0.1.0: first version. All functions of the C library, scenario replay tests, and this page.
