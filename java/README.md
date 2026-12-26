# datelogic for Java

The package `com.ricemath.datelogic` is a Java package for date logic. It reads dates written in many
forms and languages, adds and subtracts intervals, finds the weekday of a date, counts business days,
and lists dates that repeat. It uses the C library of ricemath-datelogic through the Foreign Function
and Memory API of Java. The package has no other dependency. It needs Java 22 or newer.

## Install from the source folder

You need Java 22 or newer (`javac` and `java`) and a Rust toolchain. Run these commands in the
repository.

```sh
cargo build --release -p ricemath-datelogic-capi
mkdir -p build/classes
javac --release 22 -d build/classes java/src/com/ricemath/datelogic/*.java
```

To run a program, put `build/classes` in the class path. Give the C library and allow native access:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.datelogic.library=target/release/libricemath_datelogic_capi.so \
  -cp build/classes Example.java
```

On macOS the library is `libricemath_datelogic_capi.dylib`. On Windows it is
`ricemath_datelogic_capi.dll`. You can set the environment variable `RICEMATH_DATELOGIC_LIBRARY`
instead of the property. When neither is set, Java looks for the library by its name in the library
path of the system.

## Example

```java
import com.ricemath.datelogic.DateTime;
import com.ricemath.datelogic.Datelogic;
import com.ricemath.datelogic.DatelogicException;
import com.ricemath.datelogic.Difference;
import com.ricemath.datelogic.Settings;
import java.time.Duration;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;

public class Example {
    public static void main(String[] args) {
        DateTime today = DateTime.of(ZonedDateTime.of(2040, 2, 29, 12, 0, 0, 0, ZoneOffset.UTC));
        try (Settings settings = Settings.of("en", null, null, null, null)) {
            DateTime date = Datelogic.parseParseDateText(settings, "March 7 2040", today);
            System.out.println(date.toZonedDateTime());
            System.out.println(Datelogic.arithmeticAddInterval(date, new Difference(0, 1, 0, 0, 0, 0, 0), 2, 0)
                    .toZonedDateTime());
            System.out.println(Datelogic.arithmeticAddInterval(date, Difference.of(Duration.ofDays(30)), 0, 0)
                    .toZonedDateTime());
        }
        System.out.println(Datelogic.calendarWeekday(2040, 2, 29));
        try {
            Datelogic.calendarDaysInMonth(2040, 13);
        } catch (DatelogicException error) {
            System.out.println(error.kind() + " " + error.argument() + " " + error.reason());
        }
    }
}
```

## Output

```text
2040-03-07T00:00Z
2040-04-07T00:00Z
2040-04-06T00:00Z
3
error null set/invalid-arguments
```

## Values

- A date-time goes in and out as the record `DateTime` (year, month, day, hour, minute, second, offset
  in seconds, zone index). `DateTime.of(ZonedDateTime)` and `DateTime.of(LocalDate)` make one;
  `toZonedDateTime()` and `toLocalDate()` convert back. A `ZonedDateTime` with nanoseconds is not
  valid: the library works in whole seconds. A value that Java cannot hold (an offset of a day or
  more, a second 60) stays a record, and `toZonedDateTime()` throws an error for it.
- An interval goes in and out as the record `Difference` (years, months, weeks, days, hours, minutes,
  seconds). `Difference.of(Duration)` and `toDuration()` convert. A `Duration` that is negative is not
  valid; use the argument `subtract`. An interval with years or months has no `Duration`.
- A function that needs the present time has the argument `now` or `today`. Each such function also has
  a form without that argument. This form reads the clock of the system and uses it in UTC with whole
  seconds. Give the argument when you need the same result at each run.
- The argument `kind` of an interval is a number: 0 exact, 1 semi, 2 approximate, 3 estimated. The
  argument `subtract` is 0 to add and 1 to subtract. Use `intervalKindFromName` and
  `arithmeticCalcmodeFromName` to get a number from a name.
- A function with more than one result gives a record, for example `Datelogic.CalendarNthWeekdayResult`,
  with named fields.
- Six functions have no invalid input: `calendarDaysInAllMonths`, `calendarDaysInYear`,
  `calendarIsLeapYear`, `calendarIsValidClock`, `edgeCalendarNumberedDay` and
  `edgeCalendarOrdinalDate` accept each number.

## Settings

`Settings.of(language, usOrder, holidays, workStart, workEnd)` makes the settings. `language` is a
language name, for example `"de"`. `usOrder` is `true` for month before day in a number date.
`holidays` is a map from a `LocalDate` to the name of the holiday. `workStart` and `workEnd` are
`LocalTime` values for the working day. Each argument can be `null`; then the library keeps its
default. Use the object in a try-with-resources block, or call `close()`. The classes `Recurrence`,
`DateValue` and `BusinessCalendar` work the same way: each one frees its C handle with `close()`. A
handle is not safe to free in one thread while another thread uses it. Many threads can call
functions on the same handles while no thread changes or frees them.

## Errors

A call that the library rejects throws `DatelogicException`. It has three members:

- `kind()`: `error` when the library gives a typed error, `invalid-argument` when the value cannot go
  to the library (for example `null`), and also `null-pointer`, `invalid-utf8`, `buffer-too-small`,
  `panic` and `closed` (a handle that you freed).
- `argument()`: the name of the argument that caused the error, or `null` when no one argument did.
- `reason()`: the code of the typed error, for example `parse/empty`, or a short word.

The process does not stop. You can catch the error and call the next function.

## Functions

Each method of the class `Datelogic` is static. Its name is the name of the C function without the
prefix `rm_datelogic_`, in camel case: `rm_datelogic_calendar_days_in_month` is `calendarDaysInMonth`.
Each handle has a function `..Free`; it does the same as `close()`.

<!-- functions:start -->
- `calendarIsLeapYear(long year)`: result `boolean`
- `calendarDaysInYear(long year)`: result `long`
- `calendarDaysInMonth(long year, long month)`: result `long`
- `calendarDayNumber(long year, long month, long day)`: result `long`
- `calendarDateOfDayNumber(long number)`: result `DateTime`
- `calendarDaysInAllMonths(long year)`: result `long[]`
- `calendarExpandShortYear(long twoDigits, long currentYear)`: result `long`
- `calendarDateOfOrdinal(long year, long ordinal)`: result `CalendarDateOfOrdinalResult`
- `calendarNthWeekday(long year, long n, long weekdayNumber, long month)`: result `CalendarNthWeekdayResult`
- `calendarWeekday(long year, long month, long day)`: result `long`
- `calendarEpochSeconds(DateTime value)`: result `long`
- `calendarCivilFromEpoch(long seconds)`: result `DateTime`
- `calendarIsValidDateTime(DateTime value)`: result `boolean`
- `calendarIsValidClock(long hour, long minute, long second)`: result `boolean`
- `calendarDayOfYear(long year, long month, long day)`: result `long`
- `compareCompareFields(long[] left, long[] right)`: result `int`
- `weekWeeksInYear(int firstWeekday, int ruleKind, int ruleN, long year)`: result `long`
- `weekWeekPair(int firstWeekday, int ruleKind, int ruleN, long year, long month, long day)`: result `WeekWeekPairResult`
- `weekWeekStart(int firstWeekday, int ruleKind, int ruleN, long weekYear, long week)`: result `DateTime`
- `arithmeticAddFields(DateTime value, Difference difference, int subtract)`: result `DateTime`
- `instantParseShownUtc(String text)`: result `DateTime`
- `instantFormatShownUtc(DateTime value)`: result `String`
- `settingsContextNew()`: result `Settings`
- `settingsContextFree(Settings handle)`: result `void`
- `settingsSetLanguage(Settings handle, String text)`: result `void`
- `settingsSetDateOrder(Settings handle, int usOrder)`: result `void`
- `settingsContextAddHoliday(Settings handle, String date, String name)`: result `void`
- `settingsSetWorkingDay(Settings handle, int startSeconds, int endSeconds)`: result `void`
- `parseParseDateText(Settings handle, String text, DateTime today)`: result `DateTime`
- `parseParseDateText(Settings handle, String text)`: result `DateTime`
- `formatRender(Settings handle, DateTime value, String pattern)`: result `String`
- `workingStep(Settings handle, DateTime value, long days, int backward)`: result `DateTime`
- `recurrenceRecurrenceNew()`: result `Recurrence`
- `recurrenceRecurrenceFree(Recurrence handle)`: result `void`
- `recurrenceRecurrenceSetFrequency(Recurrence handle, Settings settings, DateTime now, String text)`: result `void`
- `recurrenceRecurrenceSetFrequency(Recurrence handle, Settings settings, String text)`: result `void`
- `recurrenceSetAnchor(Recurrence handle, DateTime value)`: result `void`
- `recurrenceSetLower(Recurrence handle, DateTime value)`: result `void`
- `recurrenceSetUpper(Recurrence handle, DateTime value)`: result `void`
- `recurrenceRecurrenceDates(Recurrence handle, Settings settings, DateTime now, DateTime low, DateTime high)`: result `List<DateTime>`
- `recurrenceRecurrenceDates(Recurrence handle, Settings settings, DateTime low, DateTime high)`: result `List<DateTime>`
- `workingIsWorkingTime(Settings handle, DateTime value)`: result `boolean`
- `workingNearest(Settings handle, DateTime value, int later)`: result `DateTime`
- `businessArithAddBusinessIn(Settings handle, DateTime value, Difference difference, int kind, int subtract, long dayStart, long daySeconds, long weekDays)`: result `DateTime`
- `businessArithInvertBusinessIn(Settings handle, DateTime value, Difference difference, int kind, long dayStart, long daySeconds, long weekDays)`: result `DateTime`
- `edgeCalendarCivilFields(String text)`: result `DateTime`
- `edgeCalendarWeekdayName(long number)`: result `String`
- `edgeCalendarWeekdayNumber(String name)`: result `long`
- `edgeCalendarShown(DateTime value, int withClock)`: result `String`
- `edgeCalendarOrdinalDate(long year, double day)`: result `EdgeCalendarOrdinalDateResult`
- `edgeCalendarNumberedDay(long number)`: result `EdgeCalendarNumberedDayResult`
- `edgeCalendarNumberedWeekday(long year, long month, long weekday, long occurrence)`: result `EdgeCalendarNumberedWeekdayResult`
- `edgeCalendarWeekText(int firstWeekday, int ruleKind, int ruleN, DateTime value)`: result `String`
- `edgeCalendarWeekStartFields(int firstWeekday, int ruleKind, int ruleN, long year, long week)`: result `DateTime`
- `weekWeekoneruleParse(String text)`: result `WeekWeekoneruleParseResult`
- `weekWeekrulesWeekYearStartNumber(int firstWeekday, int ruleKind, int ruleN, long year)`: result `long`
- `weekWeekrulesWeekYearStart(int firstWeekday, int ruleKind, int ruleN, long year)`: result `DateTime`
- `weekWeekrulesWeekInCalendarYear(int firstWeekday, int ruleKind, int ruleN, long year, long month, long day)`: result `long`
- `arithmeticAddInterval(DateTime value, Difference difference, int kind, int subtract)`: result `DateTime`
- `arithmeticInvertInterval(DateTime value, Difference difference, int kind)`: result `DateTime`
- `arithmeticAddBusiness(DateTime value, Difference difference, int kind, int subtract, long dayStart, long daySeconds, long weekDays)`: result `DateTime`
- `arithmeticInvertBusiness(DateTime value, Difference difference, int kind, long dayStart, long daySeconds, long weekDays)`: result `DateTime`
- `arithmeticCalcmodeFromName(String name)`: result `int`
- `arithmeticDifference(DateTime from, DateTime to, int calcMode, long dayStart, long daySeconds, long weekDays)`: result `ArithmeticDifferenceResult`
- `arithmeticCheckSize(Difference difference, int kind)`: result `void`
- `arithmeticRangeInterrupts(Difference difference, int kind, int subtract)`: result `boolean`
- `arithmeticCivil(String function, String left, String right, int subtract)`: result `String`
- `compareCompareDurations(Difference left, Difference right, int mode, int kind, long daySeconds, long weekDays)`: result `int`
- `compareCompareTexts(String left, String right, Settings settings)`: result `int`
- `intervalCalcFromName(String name)`: result `int`
- `intervalModeName(int mode)`: result `String`
- `intervalKindName(int kind)`: result `String`
- `intervalKindFromName(String name)`: result `int`
- `intervalIntervalFieldText(Difference difference, int mode, int kind)`: result `String`
- `intervalIntervalText(Difference difference, int mode, int kind)`: result `String`
- `intervalIntervalTextCarry(Difference difference, int mode, int kind)`: result `String`
- `intervalIntervalNormalized(Difference difference, int mode, int kind, long daySeconds, long weekDays)`: result `Difference`
- `intervalIntervalLengthSeconds(Difference difference, int mode, int kind, long daySeconds, long weekDays)`: result `long`
- `intervalIntervalConvert(Difference difference, int mode, int kind, int toKind, long daySeconds, long weekDays)`: result `IntervalIntervalConvertResult`
- `intervalIntervalCombine(Difference left, Difference right, int mode, int kind, int subtract, int normalize, long daySeconds, long weekDays)`: result `Difference`
- `intervalIntervalCompare(Difference left, Difference right, int mode, int kind, long daySeconds, long weekDays)`: result `int`
- `intervalIntervalRender(Difference difference, int mode, int kind, String pattern, long daySeconds, long weekDays)`: result `String`
- `intervalIntervalRenderWith(Difference difference, int mode, int kind, String pattern, long daySeconds, long weekDays, int calc, long decimals)`: result `String`
- `intervalIntervalParse(String text, String modeWord, int noNormalize, int kind, long daySeconds, long weekDays)`: result `IntervalIntervalParseResult`
- `intervalIntervalParseWords(String text, String modeWord, int noNormalize, int kind, long daySeconds, long weekDays, Settings settings)`: result `IntervalIntervalParseWordsResult`
- `dateSetDatevalueFromCivil(String zone, DateTime fields, int preferDst)`: result `DateValue`
- `dateSetDatevalueFromUtc(String zone, long utc)`: result `DateValue`
- `dateSetDatevalueInZone(DateValue handle, String zone)`: result `DateValue`
- `dateSetDatevalueWithField(DateValue handle, String field, long value, int hasFlag, long flag)`: result `DateValue`
- `dateSetDatevalueWithFieldText(DateValue handle, String field, long value, int hasFlag, long flag)`: result `DateValue`
- `dateSetDatevalueFree(DateValue handle)`: result `void`
- `dateSetDatevalueZone(DateValue handle)`: result `String`
- `dateSetDatevalueCompact(DateValue handle)`: result `String`
- `dateSetDatevalueFields(DateValue handle)`: result `DateTime`
- `dateSetDatevalueUtcFields(DateValue handle)`: result `DateTime`
- `dateSetDatevalueEpochSeconds(DateValue handle)`: result `long`
- `dateSetDatevalueFieldsIn(DateValue handle, String zone)`: result `DateTime`
- `businessCalendarNew(Settings settings, DateTime now)`: result `BusinessCalendar`
- `businessCalendarNew(Settings settings)`: result `BusinessCalendar`
- `businessCalendarFree(BusinessCalendar handle)`: result `void`
- `businessCalendarHours(BusinessCalendar handle)`: result `BusinessCalendarHoursResult`
- `businessCalendarLen(BusinessCalendar handle)`: result `long`
- `businessCalendarIsEmpty(BusinessCalendar handle)`: result `boolean`
- `businessCalendarList(BusinessCalendar handle, long year)`: result `String`
- `businessCalendarLabelsOn(BusinessCalendar handle, DateTime value)`: result `String`
- `businessCalendarIsWorkingDay(BusinessCalendar handle, DateTime value)`: result `boolean`
- `businessCalendarIsWorkingMoment(BusinessCalendar handle, DateTime value, int checkTime)`: result `boolean`
- `businessCalendarNext(BusinessCalendar handle, DateTime value, long offset, int checkTime)`: result `DateTime`
- `businessCalendarPrevious(BusinessCalendar handle, DateTime value, long offset, int checkTime)`: result `DateTime`
- `businessCalendarNearest(BusinessCalendar handle, DateTime value, int later)`: result `DateTime`
- `errorErrorFromCode(String code)`: result `int`
- `encodingIsKnown(String name)`: result `boolean`
- `encodingDecode(String name, String bytes)`: result `String`
- `encodingAutoCandidates(String language)`: result `String`
- `languageWordtableMonthOf(String language, String word)`: result `long`
- `languageWordtableWeekdayOf(String language, String word)`: result `long`
- `languageWordtableOrdinal(String language, long number)`: result `String`
- `languageWordtableToEnglish(String language, String text, int names)`: result `String`
- `navigationWeekdayFromText(String language, String text)`: result `long`
- `navigationUtcSeconds(String zone, DateTime local)`: result `long`
- `suppliedDateTextFlags(String text)`: result `int`
- `suppliedTimeTextFlags(String text)`: result `int`
- `parseShortYear(long twoDigits, int ruleKind, int ruleN, long currentYear)`: result `long`
- `parseParseIsoDate(String text, DateTime today, int ruleKind, int ruleN)`: result `DateTime`
- `parseParseIsoDate(String text, int ruleKind, int ruleN)`: result `DateTime`
- `parseTextReadTimeText(String text)`: result `long`
- `patternParseWithPattern(Settings handle, String pattern, String text)`: result `PatternParseWithPatternResult`
- `recurrenceRecurrenceFrequencyText(Recurrence handle)`: result `String`
- `recurrenceRecurrenceDescribe(Recurrence handle)`: result `String`
- `recurrenceRecurrenceModifierText(Recurrence handle)`: result `String`
- `recurrenceRecurrenceNth(Recurrence handle, Settings settings, DateTime now, long n)`: result `RecurrenceRecurrenceNthResult`
- `recurrenceRecurrenceNth(Recurrence handle, Settings settings, long n)`: result `RecurrenceRecurrenceNthResult`
- `recurrenceFrequencyParse(String text)`: result `void`
- `recurrenceFrequencyText(String text)`: result `String`
- `recurrenceFrequencyIsFixedDate(String text)`: result `boolean`
- `recurrenceShown(DateTime value)`: result `String`
- `settingsContextGet(Settings handle, String name)`: result `String`
- `settingsContextFirstWeekday(Settings handle)`: result `int`
- `settingsContextUsOrder(Settings handle)`: result `boolean`
- `settingsContextAllHours(Settings handle)`: result `boolean`
- `settingsContextNearestPrefersLater(Settings handle)`: result `boolean`
- `zoneEventsSecondsOf(DateTime value)`: result `long`
- `zoneEventsFieldsFrom(long seconds)`: result `DateTime`
- `textSessionShown(DateTime value)`: result `String`
<!-- functions:end -->

## Functions that this package does not have

These Rust functions have no Java method. The reason follows each name.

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

- 0.1.0: first version. It has one Java method for each function of the C library, the classes
  `Settings`, `Recurrence`, `DateValue` and `BusinessCalendar`, the records `DateTime` and
  `Difference` with conversions to and from `java.time`, and `DatelogicException`.
