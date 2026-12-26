package com.ricemath.datelogic;

import java.util.List;

/** One static method for each function of the C library. Written by tools/gen_java.py; do not edit. */
public final class Datelogic {
    private Datelogic() {}

    /**
     * The results of {@link #calendarDateOfOrdinal}.
     *
     * @param month the C output {@code out_month}
     * @param day the C output {@code out_day}
     */
    public record CalendarDateOfOrdinalResult(long month, long day) {}

    /**
     * The results of {@link #calendarNthWeekday}.
     *
     * @param found the C output {@code out_found}
     * @param value the C output {@code out}
     */
    public record CalendarNthWeekdayResult(boolean found, DateTime value) {}

    /**
     * The results of {@link #weekWeekPair}.
     *
     * @param weekYear the C output {@code out_week_year}
     * @param week the C output {@code out_week}
     */
    public record WeekWeekPairResult(long weekYear, long week) {}

    /**
     * The results of {@link #edgeCalendarOrdinalDate}.
     *
     * @param value the C output {@code out}
     * @param found the C output {@code found}
     * @param hasFraction the C output {@code has_fraction}
     */
    public record EdgeCalendarOrdinalDateResult(DateTime value, boolean found, boolean hasFraction) {}

    /**
     * The results of {@link #edgeCalendarNumberedDay}.
     *
     * @param value the C output {@code out}
     * @param found the C output {@code found}
     */
    public record EdgeCalendarNumberedDayResult(DateTime value, boolean found) {}

    /**
     * The results of {@link #edgeCalendarNumberedWeekday}.
     *
     * @param value the C output {@code out}
     * @param found the C output {@code found}
     */
    public record EdgeCalendarNumberedWeekdayResult(DateTime value, boolean found) {}

    /**
     * The results of {@link #weekWeekoneruleParse}.
     *
     * @param kind the C output {@code out_kind}
     * @param n the C output {@code out_n}
     */
    public record WeekWeekoneruleParseResult(int kind, int n) {}

    /**
     * The results of {@link #arithmeticDifference}.
     *
     * @param value the C output {@code out}
     * @param mode the C output {@code out_mode}
     */
    public record ArithmeticDifferenceResult(Difference value, int mode) {}

    /**
     * The results of {@link #intervalIntervalConvert}.
     *
     * @param value the C output {@code out}
     * @param kind the C output {@code out_kind}
     */
    public record IntervalIntervalConvertResult(Difference value, int kind) {}

    /**
     * The results of {@link #intervalIntervalParse}.
     *
     * @param value the C output {@code out}
     * @param mode the C output {@code out_mode}
     * @param kind the C output {@code out_kind}
     */
    public record IntervalIntervalParseResult(Difference value, int mode, int kind) {}

    /**
     * The results of {@link #intervalIntervalParseWords}.
     *
     * @param value the C output {@code out}
     * @param mode the C output {@code out_mode}
     * @param kind the C output {@code out_kind}
     */
    public record IntervalIntervalParseWordsResult(Difference value, int mode, int kind) {}

    /**
     * The results of {@link #businessCalendarHours}.
     *
     * @param start the C output {@code start}
     * @param end the C output {@code end}
     */
    public record BusinessCalendarHoursResult(long start, long end) {}

    /**
     * The results of {@link #patternParseWithPattern}.
     *
     * @param utc the C output {@code out_utc}
     * @param offset the C output {@code out_offset}
     */
    public record PatternParseWithPatternResult(long utc, long offset) {}

    /**
     * The results of {@link #recurrenceRecurrenceNth}.
     *
     * @param value the C output {@code out}
     * @param found the C output {@code found}
     */
    public record RecurrenceRecurrenceNthResult(DateTime value, boolean found) {}

    /**
     * Calls the C function {@code rm_datelogic_calendar_is_leap_year}.
     *
     * @param year the C argument {@code year}
     * @return the output {@code out}
     */
    public static boolean calendarIsLeapYear(long year) {
        final Object[] r = Native.call("calendar_is_leap_year", year);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_days_in_year}.
     *
     * @param year the C argument {@code year}
     * @return the output {@code out}
     */
    public static long calendarDaysInYear(long year) {
        final Object[] r = Native.call("calendar_days_in_year", year);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_days_in_month}.
     *
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @return the output {@code out}
     */
    public static long calendarDaysInMonth(long year, long month) {
        final Object[] r = Native.call("calendar_days_in_month", year, month);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_day_number}.
     *
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @param day the C argument {@code day}
     * @return the output {@code out}
     */
    public static long calendarDayNumber(long year, long month, long day) {
        final Object[] r = Native.call("calendar_day_number", year, month, day);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_date_of_day_number}.
     *
     * @param number the C argument {@code number}
     * @return the output {@code out}
     */
    public static DateTime calendarDateOfDayNumber(long number) {
        final Object[] r = Native.call("calendar_date_of_day_number", number);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_days_in_all_months}.
     *
     * @param year the C argument {@code year}
     * @return the output {@code out}
     */
    public static long[] calendarDaysInAllMonths(long year) {
        final Object[] r = Native.call("calendar_days_in_all_months", year);
        return (long[]) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_expand_short_year}.
     *
     * @param twoDigits the C argument {@code two_digits}
     * @param currentYear the C argument {@code current_year}
     * @return the output {@code out}
     */
    public static long calendarExpandShortYear(long twoDigits, long currentYear) {
        final Object[] r = Native.call("calendar_expand_short_year", twoDigits, currentYear);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_date_of_ordinal}.
     *
     * @param year the C argument {@code year}
     * @param ordinal the C argument {@code ordinal}
     * @return the outputs of the C function
     */
    public static CalendarDateOfOrdinalResult calendarDateOfOrdinal(long year, long ordinal) {
        final Object[] r = Native.call("calendar_date_of_ordinal", year, ordinal);
        return new CalendarDateOfOrdinalResult((Long) r[0], (Long) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_nth_weekday}.
     *
     * @param year the C argument {@code year}
     * @param n the C argument {@code n}
     * @param weekdayNumber the C argument {@code weekday_number}
     * @param month the C argument {@code month}
     * @return the outputs of the C function
     */
    public static CalendarNthWeekdayResult calendarNthWeekday(long year, long n, long weekdayNumber, long month) {
        final Object[] r = Native.call("calendar_nth_weekday", year, n, weekdayNumber, month);
        return new CalendarNthWeekdayResult((Boolean) r[0], (DateTime) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_weekday}.
     *
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @param day the C argument {@code day}
     * @return the output {@code out}
     */
    public static long calendarWeekday(long year, long month, long day) {
        final Object[] r = Native.call("calendar_weekday", year, month, day);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_epoch_seconds}.
     *
     * @param value the C argument {@code value}
     * @return the output {@code out}
     */
    public static long calendarEpochSeconds(DateTime value) {
        final Object[] r = Native.call("calendar_epoch_seconds", value);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_civil_from_epoch}.
     *
     * @param seconds the C argument {@code seconds}
     * @return the output {@code out}
     */
    public static DateTime calendarCivilFromEpoch(long seconds) {
        final Object[] r = Native.call("calendar_civil_from_epoch", seconds);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_is_valid_date_time}.
     *
     * @param value the C argument {@code value}
     * @return the output {@code out}
     */
    public static boolean calendarIsValidDateTime(DateTime value) {
        final Object[] r = Native.call("calendar_is_valid_date_time", value);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_is_valid_clock}.
     *
     * @param hour the C argument {@code hour}
     * @param minute the C argument {@code minute}
     * @param second the C argument {@code second}
     * @return the output {@code out}
     */
    public static boolean calendarIsValidClock(long hour, long minute, long second) {
        final Object[] r = Native.call("calendar_is_valid_clock", hour, minute, second);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_calendar_day_of_year}.
     *
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @param day the C argument {@code day}
     * @return the output {@code out}
     */
    public static long calendarDayOfYear(long year, long month, long day) {
        final Object[] r = Native.call("calendar_day_of_year", year, month, day);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_compare_compare_fields}.
     *
     * @param left the C argument {@code left}
     * @param right the C argument {@code right}
     * @return the output {@code out}
     */
    public static int compareCompareFields(long[] left, long[] right) {
        final Object[] r = Native.call("compare_compare_fields", left, right);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_week_weeks_in_year}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param year the C argument {@code year}
     * @return the output {@code out}
     */
    public static long weekWeeksInYear(int firstWeekday, int ruleKind, int ruleN, long year) {
        final Object[] r = Native.call("week_weeks_in_year", firstWeekday, ruleKind, ruleN, year);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_week_week_pair}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @param day the C argument {@code day}
     * @return the outputs of the C function
     */
    public static WeekWeekPairResult weekWeekPair(int firstWeekday, int ruleKind, int ruleN, long year, long month, long day) {
        final Object[] r = Native.call("week_week_pair", firstWeekday, ruleKind, ruleN, year, month, day);
        return new WeekWeekPairResult((Long) r[0], (Long) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_week_week_start}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param weekYear the C argument {@code week_year}
     * @param week the C argument {@code week}
     * @return the output {@code out}
     */
    public static DateTime weekWeekStart(int firstWeekday, int ruleKind, int ruleN, long weekYear, long week) {
        final Object[] r = Native.call("week_week_start", firstWeekday, ruleKind, ruleN, weekYear, week);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_add_fields}.
     *
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param subtract the C argument {@code subtract}
     * @return the output {@code out}
     */
    public static DateTime arithmeticAddFields(DateTime value, Difference difference, int subtract) {
        final Object[] r = Native.call("arithmetic_add_fields", value, difference, subtract);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_instant_parse_shown_utc}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static DateTime instantParseShownUtc(String text) {
        final Object[] r = Native.call("instant_parse_shown_utc", text);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_instant_format_shown_utc}.
     *
     * @param value the C argument {@code value}
     * @return the output {@code text}
     */
    public static String instantFormatShownUtc(DateTime value) {
        final Object[] r = Native.call("instant_format_shown_utc", value);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_new}.
     *
     * @return the output {@code settings}
     */
    public static Settings settingsContextNew() {
        final Object[] r = Native.call("settings_context_new");
        return (Settings) r[0];
    }

    /**
     * Frees the handle (the C function {@code rm_datelogic_settings_context_free}). A second call does nothing.
     *
     * @param handle the handle to free
     */
    public static void settingsContextFree(Settings handle) {
        handle.close();
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_set_language}.
     *
     * @param handle the C argument {@code handle}
     * @param text the C argument {@code text}
     */
    public static void settingsSetLanguage(Settings handle, String text) {
        final Object[] r = Native.call("settings_set_language", handle, text);
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_set_date_order}.
     *
     * @param handle the C argument {@code handle}
     * @param usOrder the C argument {@code us_order}
     */
    public static void settingsSetDateOrder(Settings handle, int usOrder) {
        final Object[] r = Native.call("settings_set_date_order", handle, usOrder);
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_add_holiday}.
     *
     * @param handle the C argument {@code handle}
     * @param date the C argument {@code date}
     * @param name the C argument {@code name}
     */
    public static void settingsContextAddHoliday(Settings handle, String date, String name) {
        final Object[] r = Native.call("settings_context_add_holiday", handle, date, name);
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_set_working_day}.
     *
     * @param handle the C argument {@code handle}
     * @param startSeconds the C argument {@code start_seconds}
     * @param endSeconds the C argument {@code end_seconds}
     */
    public static void settingsSetWorkingDay(Settings handle, int startSeconds, int endSeconds) {
        final Object[] r = Native.call("settings_set_working_day", handle, startSeconds, endSeconds);
    }

    /**
     * Calls the C function {@code rm_datelogic_parse_parse_date_text}.
     *
     * @param handle the C argument {@code handle}
     * @param text the C argument {@code text}
     * @param today the C argument {@code today}
     * @return the output {@code out}
     */
    public static DateTime parseParseDateText(Settings handle, String text, DateTime today) {
        final Object[] r = Native.call("parse_parse_date_text", handle, text, today);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_parse_parse_date_text}.
     *
     * The present time is the clock of the system (UTC, whole seconds).
     *
     * @param handle the C argument {@code handle}
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static DateTime parseParseDateText(Settings handle, String text) {
        return parseParseDateText(handle, text, Native.clock());
    }

    /**
     * Calls the C function {@code rm_datelogic_format_render}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param pattern the C argument {@code pattern}
     * @return the output {@code text}
     */
    public static String formatRender(Settings handle, DateTime value, String pattern) {
        final Object[] r = Native.call("format_render", handle, value, pattern);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_working_step}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param days the C argument {@code days}
     * @param backward the C argument {@code backward}
     * @return the output {@code out}
     */
    public static DateTime workingStep(Settings handle, DateTime value, long days, int backward) {
        final Object[] r = Native.call("working_step", handle, value, days, backward);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_new}.
     *
     * @return the output {@code recurrence}
     */
    public static Recurrence recurrenceRecurrenceNew() {
        final Object[] r = Native.call("recurrence_recurrence_new");
        return (Recurrence) r[0];
    }

    /**
     * Frees the handle (the C function {@code rm_datelogic_recurrence_recurrence_free}). A second call does nothing.
     *
     * @param handle the handle to free
     */
    public static void recurrenceRecurrenceFree(Recurrence handle) {
        handle.close();
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_set_frequency}.
     *
     * @param handle the C argument {@code handle}
     * @param settings the C argument {@code settings}
     * @param now the C argument {@code now}
     * @param text the C argument {@code text}
     */
    public static void recurrenceRecurrenceSetFrequency(Recurrence handle, Settings settings, DateTime now, String text) {
        final Object[] r = Native.call("recurrence_recurrence_set_frequency", handle, settings, now, text);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_set_frequency}.
     *
     * The present time is the clock of the system (UTC, whole seconds).
     *
     * @param handle the C argument {@code handle}
     * @param settings the C argument {@code settings}
     * @param text the C argument {@code text}
     */
    public static void recurrenceRecurrenceSetFrequency(Recurrence handle, Settings settings, String text) {
        recurrenceRecurrenceSetFrequency(handle, settings, Native.clock(), text);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_set_anchor}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     */
    public static void recurrenceSetAnchor(Recurrence handle, DateTime value) {
        final Object[] r = Native.call("recurrence_set_anchor", handle, value);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_set_lower}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     */
    public static void recurrenceSetLower(Recurrence handle, DateTime value) {
        final Object[] r = Native.call("recurrence_set_lower", handle, value);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_set_upper}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     */
    public static void recurrenceSetUpper(Recurrence handle, DateTime value) {
        final Object[] r = Native.call("recurrence_set_upper", handle, value);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_dates}.
     *
     * @param handle the C argument {@code handle}
     * @param settings the C argument {@code settings}
     * @param now the C argument {@code now}
     * @param low the C argument {@code low}
     * @param high the C argument {@code high}
     * @return the output {@code dates}
     */
    public static List<DateTime> recurrenceRecurrenceDates(Recurrence handle, Settings settings, DateTime now, DateTime low, DateTime high) {
        final Object[] r = Native.call("recurrence_recurrence_dates", handle, settings, now, low, high);
        return Native.dateTimes(r[0]);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_dates}.
     *
     * The present time is the clock of the system (UTC, whole seconds).
     *
     * @param handle the C argument {@code handle}
     * @param settings the C argument {@code settings}
     * @param low the C argument {@code low}
     * @param high the C argument {@code high}
     * @return the output {@code dates}
     */
    public static List<DateTime> recurrenceRecurrenceDates(Recurrence handle, Settings settings, DateTime low, DateTime high) {
        return recurrenceRecurrenceDates(handle, settings, Native.clock(), low, high);
    }

    /**
     * Calls the C function {@code rm_datelogic_working_is_working_time}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @return the output {@code out}
     */
    public static boolean workingIsWorkingTime(Settings handle, DateTime value) {
        final Object[] r = Native.call("working_is_working_time", handle, value);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_working_nearest}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param later the C argument {@code later}
     * @return the output {@code out}
     */
    public static DateTime workingNearest(Settings handle, DateTime value, int later) {
        final Object[] r = Native.call("working_nearest", handle, value, later);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_arith_add_business_in}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @param subtract the C argument {@code subtract}
     * @param dayStart the C argument {@code day_start}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static DateTime businessArithAddBusinessIn(Settings handle, DateTime value, Difference difference, int kind, int subtract, long dayStart, long daySeconds, long weekDays) {
        final Object[] r = Native.call("business_arith_add_business_in", handle, value, difference, kind, subtract, dayStart, daySeconds, weekDays);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_arith_invert_business_in}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @param dayStart the C argument {@code day_start}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static DateTime businessArithInvertBusinessIn(Settings handle, DateTime value, Difference difference, int kind, long dayStart, long daySeconds, long weekDays) {
        final Object[] r = Native.call("business_arith_invert_business_in", handle, value, difference, kind, dayStart, daySeconds, weekDays);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_civil_fields}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static DateTime edgeCalendarCivilFields(String text) {
        final Object[] r = Native.call("edge_calendar_civil_fields", text);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_weekday_name}.
     *
     * @param number the C argument {@code number}
     * @return the output {@code text}
     */
    public static String edgeCalendarWeekdayName(long number) {
        final Object[] r = Native.call("edge_calendar_weekday_name", number);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_weekday_number}.
     *
     * @param name the C argument {@code name}
     * @return the output {@code out}
     */
    public static long edgeCalendarWeekdayNumber(String name) {
        final Object[] r = Native.call("edge_calendar_weekday_number", name);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_shown}.
     *
     * @param value the C argument {@code value}
     * @param withClock the C argument {@code with_clock}
     * @return the output {@code text}
     */
    public static String edgeCalendarShown(DateTime value, int withClock) {
        final Object[] r = Native.call("edge_calendar_shown", value, withClock);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_ordinal_date}.
     *
     * @param year the C argument {@code year}
     * @param day the C argument {@code day}
     * @return the outputs of the C function
     */
    public static EdgeCalendarOrdinalDateResult edgeCalendarOrdinalDate(long year, double day) {
        final Object[] r = Native.call("edge_calendar_ordinal_date", year, day);
        return new EdgeCalendarOrdinalDateResult((DateTime) r[0], (Boolean) r[1], (Boolean) r[2]);
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_numbered_day}.
     *
     * @param number the C argument {@code number}
     * @return the outputs of the C function
     */
    public static EdgeCalendarNumberedDayResult edgeCalendarNumberedDay(long number) {
        final Object[] r = Native.call("edge_calendar_numbered_day", number);
        return new EdgeCalendarNumberedDayResult((DateTime) r[0], (Boolean) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_numbered_weekday}.
     *
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @param weekday the C argument {@code weekday}
     * @param occurrence the C argument {@code occurrence}
     * @return the outputs of the C function
     */
    public static EdgeCalendarNumberedWeekdayResult edgeCalendarNumberedWeekday(long year, long month, long weekday, long occurrence) {
        final Object[] r = Native.call("edge_calendar_numbered_weekday", year, month, weekday, occurrence);
        return new EdgeCalendarNumberedWeekdayResult((DateTime) r[0], (Boolean) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_week_text}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param value the C argument {@code value}
     * @return the output {@code text}
     */
    public static String edgeCalendarWeekText(int firstWeekday, int ruleKind, int ruleN, DateTime value) {
        final Object[] r = Native.call("edge_calendar_week_text", firstWeekday, ruleKind, ruleN, value);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_edge_calendar_week_start_fields}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param year the C argument {@code year}
     * @param week the C argument {@code week}
     * @return the output {@code out}
     */
    public static DateTime edgeCalendarWeekStartFields(int firstWeekday, int ruleKind, int ruleN, long year, long week) {
        final Object[] r = Native.call("edge_calendar_week_start_fields", firstWeekday, ruleKind, ruleN, year, week);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_week_weekonerule_parse}.
     *
     * @param text the C argument {@code text}
     * @return the outputs of the C function
     */
    public static WeekWeekoneruleParseResult weekWeekoneruleParse(String text) {
        final Object[] r = Native.call("week_weekonerule_parse", text);
        return new WeekWeekoneruleParseResult((Integer) r[0], (Integer) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_week_weekrules_week_year_start_number}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param year the C argument {@code year}
     * @return the output {@code out}
     */
    public static long weekWeekrulesWeekYearStartNumber(int firstWeekday, int ruleKind, int ruleN, long year) {
        final Object[] r = Native.call("week_weekrules_week_year_start_number", firstWeekday, ruleKind, ruleN, year);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_week_weekrules_week_year_start}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param year the C argument {@code year}
     * @return the output {@code out}
     */
    public static DateTime weekWeekrulesWeekYearStart(int firstWeekday, int ruleKind, int ruleN, long year) {
        final Object[] r = Native.call("week_weekrules_week_year_start", firstWeekday, ruleKind, ruleN, year);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_week_weekrules_week_in_calendar_year}.
     *
     * @param firstWeekday the C argument {@code first_weekday}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param year the C argument {@code year}
     * @param month the C argument {@code month}
     * @param day the C argument {@code day}
     * @return the output {@code out}
     */
    public static long weekWeekrulesWeekInCalendarYear(int firstWeekday, int ruleKind, int ruleN, long year, long month, long day) {
        final Object[] r = Native.call("week_weekrules_week_in_calendar_year", firstWeekday, ruleKind, ruleN, year, month, day);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_add_interval}.
     *
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @param subtract the C argument {@code subtract}
     * @return the output {@code out}
     */
    public static DateTime arithmeticAddInterval(DateTime value, Difference difference, int kind, int subtract) {
        final Object[] r = Native.call("arithmetic_add_interval", value, difference, kind, subtract);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_invert_interval}.
     *
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @return the output {@code out}
     */
    public static DateTime arithmeticInvertInterval(DateTime value, Difference difference, int kind) {
        final Object[] r = Native.call("arithmetic_invert_interval", value, difference, kind);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_add_business}.
     *
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @param subtract the C argument {@code subtract}
     * @param dayStart the C argument {@code day_start}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static DateTime arithmeticAddBusiness(DateTime value, Difference difference, int kind, int subtract, long dayStart, long daySeconds, long weekDays) {
        final Object[] r = Native.call("arithmetic_add_business", value, difference, kind, subtract, dayStart, daySeconds, weekDays);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_invert_business}.
     *
     * @param value the C argument {@code value}
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @param dayStart the C argument {@code day_start}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static DateTime arithmeticInvertBusiness(DateTime value, Difference difference, int kind, long dayStart, long daySeconds, long weekDays) {
        final Object[] r = Native.call("arithmetic_invert_business", value, difference, kind, dayStart, daySeconds, weekDays);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_calcmode_from_name}.
     *
     * @param name the C argument {@code name}
     * @return the output {@code out}
     */
    public static int arithmeticCalcmodeFromName(String name) {
        final Object[] r = Native.call("arithmetic_calcmode_from_name", name);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_difference}.
     *
     * @param from the C argument {@code from}
     * @param to the C argument {@code to}
     * @param calcMode the C argument {@code calc_mode}
     * @param dayStart the C argument {@code day_start}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the outputs of the C function
     */
    public static ArithmeticDifferenceResult arithmeticDifference(DateTime from, DateTime to, int calcMode, long dayStart, long daySeconds, long weekDays) {
        final Object[] r = Native.call("arithmetic_difference", from, to, calcMode, dayStart, daySeconds, weekDays);
        return new ArithmeticDifferenceResult((Difference) r[0], (Integer) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_check_size}.
     *
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     */
    public static void arithmeticCheckSize(Difference difference, int kind) {
        final Object[] r = Native.call("arithmetic_check_size", difference, kind);
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_range_interrupts}.
     *
     * @param difference the C argument {@code difference}
     * @param kind the C argument {@code kind}
     * @param subtract the C argument {@code subtract}
     * @return the output {@code out}
     */
    public static boolean arithmeticRangeInterrupts(Difference difference, int kind, int subtract) {
        final Object[] r = Native.call("arithmetic_range_interrupts", difference, kind, subtract);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_arithmetic_civil}.
     *
     * @param function the C argument {@code function}
     * @param left the C argument {@code left}
     * @param right the C argument {@code right}
     * @param subtract the C argument {@code subtract}
     * @return the output {@code text}
     */
    public static String arithmeticCivil(String function, String left, String right, int subtract) {
        final Object[] r = Native.call("arithmetic_civil", function, left, right, subtract);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_compare_compare_durations}.
     *
     * @param left the C argument {@code left}
     * @param right the C argument {@code right}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static int compareCompareDurations(Difference left, Difference right, int mode, int kind, long daySeconds, long weekDays) {
        final Object[] r = Native.call("compare_compare_durations", left, right, mode, kind, daySeconds, weekDays);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_compare_compare_texts}.
     *
     * @param left the C argument {@code left}
     * @param right the C argument {@code right}
     * @param settings the C argument {@code settings}
     * @return the output {@code out}
     */
    public static int compareCompareTexts(String left, String right, Settings settings) {
        final Object[] r = Native.call("compare_compare_texts", left, right, settings);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_calc_from_name}.
     *
     * @param name the C argument {@code name}
     * @return the output {@code out}
     */
    public static int intervalCalcFromName(String name) {
        final Object[] r = Native.call("interval_calc_from_name", name);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_mode_name}.
     *
     * @param mode the C argument {@code mode}
     * @return the output {@code text}
     */
    public static String intervalModeName(int mode) {
        final Object[] r = Native.call("interval_mode_name", mode);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_kind_name}.
     *
     * @param kind the C argument {@code kind}
     * @return the output {@code text}
     */
    public static String intervalKindName(int kind) {
        final Object[] r = Native.call("interval_kind_name", kind);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_kind_from_name}.
     *
     * @param name the C argument {@code name}
     * @return the output {@code out}
     */
    public static int intervalKindFromName(String name) {
        final Object[] r = Native.call("interval_kind_from_name", name);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_field_text}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @return the output {@code text}
     */
    public static String intervalIntervalFieldText(Difference difference, int mode, int kind) {
        final Object[] r = Native.call("interval_interval_field_text", difference, mode, kind);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_text}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @return the output {@code text}
     */
    public static String intervalIntervalText(Difference difference, int mode, int kind) {
        final Object[] r = Native.call("interval_interval_text", difference, mode, kind);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_text_carry}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @return the output {@code text}
     */
    public static String intervalIntervalTextCarry(Difference difference, int mode, int kind) {
        final Object[] r = Native.call("interval_interval_text_carry", difference, mode, kind);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_normalized}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static Difference intervalIntervalNormalized(Difference difference, int mode, int kind, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_normalized", difference, mode, kind, daySeconds, weekDays);
        return (Difference) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_length_seconds}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static long intervalIntervalLengthSeconds(Difference difference, int mode, int kind, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_length_seconds", difference, mode, kind, daySeconds, weekDays);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_convert}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param toKind the C argument {@code to_kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the outputs of the C function
     */
    public static IntervalIntervalConvertResult intervalIntervalConvert(Difference difference, int mode, int kind, int toKind, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_convert", difference, mode, kind, toKind, daySeconds, weekDays);
        return new IntervalIntervalConvertResult((Difference) r[0], (Integer) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_combine}.
     *
     * @param left the C argument {@code left}
     * @param right the C argument {@code right}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param subtract the C argument {@code subtract}
     * @param normalize the C argument {@code normalize}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static Difference intervalIntervalCombine(Difference left, Difference right, int mode, int kind, int subtract, int normalize, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_combine", left, right, mode, kind, subtract, normalize, daySeconds, weekDays);
        return (Difference) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_compare}.
     *
     * @param left the C argument {@code left}
     * @param right the C argument {@code right}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code out}
     */
    public static int intervalIntervalCompare(Difference left, Difference right, int mode, int kind, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_compare", left, right, mode, kind, daySeconds, weekDays);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_render}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param pattern the C argument {@code pattern}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the output {@code text}
     */
    public static String intervalIntervalRender(Difference difference, int mode, int kind, String pattern, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_render", difference, mode, kind, pattern, daySeconds, weekDays);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_render_with}.
     *
     * @param difference the C argument {@code difference}
     * @param mode the C argument {@code mode}
     * @param kind the C argument {@code kind}
     * @param pattern the C argument {@code pattern}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @param calc the C argument {@code calc}
     * @param decimals the C argument {@code decimals}
     * @return the output {@code text}
     */
    public static String intervalIntervalRenderWith(Difference difference, int mode, int kind, String pattern, long daySeconds, long weekDays, int calc, long decimals) {
        final Object[] r = Native.call("interval_interval_render_with", difference, mode, kind, pattern, daySeconds, weekDays, calc, decimals);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_parse}.
     *
     * @param text the C argument {@code text}
     * @param modeWord the C argument {@code mode_word}
     * @param noNormalize the C argument {@code no_normalize}
     * @param kind the C argument {@code kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @return the outputs of the C function
     */
    public static IntervalIntervalParseResult intervalIntervalParse(String text, String modeWord, int noNormalize, int kind, long daySeconds, long weekDays) {
        final Object[] r = Native.call("interval_interval_parse", text, modeWord, noNormalize, kind, daySeconds, weekDays);
        return new IntervalIntervalParseResult((Difference) r[0], (Integer) r[1], (Integer) r[2]);
    }

    /**
     * Calls the C function {@code rm_datelogic_interval_interval_parse_words}.
     *
     * @param text the C argument {@code text}
     * @param modeWord the C argument {@code mode_word}
     * @param noNormalize the C argument {@code no_normalize}
     * @param kind the C argument {@code kind}
     * @param daySeconds the C argument {@code day_seconds}
     * @param weekDays the C argument {@code week_days}
     * @param settings the C argument {@code settings}
     * @return the outputs of the C function
     */
    public static IntervalIntervalParseWordsResult intervalIntervalParseWords(String text, String modeWord, int noNormalize, int kind, long daySeconds, long weekDays, Settings settings) {
        final Object[] r = Native.call("interval_interval_parse_words", text, modeWord, noNormalize, kind, daySeconds, weekDays, settings);
        return new IntervalIntervalParseWordsResult((Difference) r[0], (Integer) r[1], (Integer) r[2]);
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_from_civil}.
     *
     * @param zone the C argument {@code zone}
     * @param fields the C argument {@code fields}
     * @param preferDst the C argument {@code prefer_dst}
     * @return the output {@code datevalue}
     */
    public static DateValue dateSetDatevalueFromCivil(String zone, DateTime fields, int preferDst) {
        final Object[] r = Native.call("date_set_datevalue_from_civil", zone, fields, preferDst);
        return (DateValue) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_from_utc}.
     *
     * @param zone the C argument {@code zone}
     * @param utc the C argument {@code utc}
     * @return the output {@code datevalue}
     */
    public static DateValue dateSetDatevalueFromUtc(String zone, long utc) {
        final Object[] r = Native.call("date_set_datevalue_from_utc", zone, utc);
        return (DateValue) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_in_zone}.
     *
     * @param handle the C argument {@code handle}
     * @param zone the C argument {@code zone}
     * @return the output {@code datevalue}
     */
    public static DateValue dateSetDatevalueInZone(DateValue handle, String zone) {
        final Object[] r = Native.call("date_set_datevalue_in_zone", handle, zone);
        return (DateValue) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_with_field}.
     *
     * @param handle the C argument {@code handle}
     * @param field the C argument {@code field}
     * @param value the C argument {@code value}
     * @param hasFlag the C argument {@code has_flag}
     * @param flag the C argument {@code flag}
     * @return the output {@code datevalue}
     */
    public static DateValue dateSetDatevalueWithField(DateValue handle, String field, long value, int hasFlag, long flag) {
        final Object[] r = Native.call("date_set_datevalue_with_field", handle, field, value, hasFlag, flag);
        return (DateValue) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_with_field_text}.
     *
     * @param handle the C argument {@code handle}
     * @param field the C argument {@code field}
     * @param value the C argument {@code value}
     * @param hasFlag the C argument {@code has_flag}
     * @param flag the C argument {@code flag}
     * @return the output {@code datevalue}
     */
    public static DateValue dateSetDatevalueWithFieldText(DateValue handle, String field, long value, int hasFlag, long flag) {
        final Object[] r = Native.call("date_set_datevalue_with_field_text", handle, field, value, hasFlag, flag);
        return (DateValue) r[0];
    }

    /**
     * Frees the handle (the C function {@code rm_datelogic_date_set_datevalue_free}). A second call does nothing.
     *
     * @param handle the handle to free
     */
    public static void dateSetDatevalueFree(DateValue handle) {
        handle.close();
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_zone}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code text}
     */
    public static String dateSetDatevalueZone(DateValue handle) {
        final Object[] r = Native.call("date_set_datevalue_zone", handle);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_compact}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code text}
     */
    public static String dateSetDatevalueCompact(DateValue handle) {
        final Object[] r = Native.call("date_set_datevalue_compact", handle);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_fields}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static DateTime dateSetDatevalueFields(DateValue handle) {
        final Object[] r = Native.call("date_set_datevalue_fields", handle);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_utc_fields}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static DateTime dateSetDatevalueUtcFields(DateValue handle) {
        final Object[] r = Native.call("date_set_datevalue_utc_fields", handle);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_epoch_seconds}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static long dateSetDatevalueEpochSeconds(DateValue handle) {
        final Object[] r = Native.call("date_set_datevalue_epoch_seconds", handle);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_date_set_datevalue_fields_in}.
     *
     * @param handle the C argument {@code handle}
     * @param zone the C argument {@code zone}
     * @return the output {@code out}
     */
    public static DateTime dateSetDatevalueFieldsIn(DateValue handle, String zone) {
        final Object[] r = Native.call("date_set_datevalue_fields_in", handle, zone);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_new}.
     *
     * @param settings the C argument {@code settings}
     * @param now the C argument {@code now}
     * @return the output {@code business_calendar}
     */
    public static BusinessCalendar businessCalendarNew(Settings settings, DateTime now) {
        final Object[] r = Native.call("business_calendar_new", settings, now);
        return (BusinessCalendar) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_new}.
     *
     * The present time is the clock of the system (UTC, whole seconds).
     *
     * @param settings the C argument {@code settings}
     * @return the output {@code business_calendar}
     */
    public static BusinessCalendar businessCalendarNew(Settings settings) {
        return businessCalendarNew(settings, Native.clock());
    }

    /**
     * Frees the handle (the C function {@code rm_datelogic_business_calendar_free}). A second call does nothing.
     *
     * @param handle the handle to free
     */
    public static void businessCalendarFree(BusinessCalendar handle) {
        handle.close();
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_hours}.
     *
     * @param handle the C argument {@code handle}
     * @return the outputs of the C function
     */
    public static BusinessCalendarHoursResult businessCalendarHours(BusinessCalendar handle) {
        final Object[] r = Native.call("business_calendar_hours", handle);
        return new BusinessCalendarHoursResult((Long) r[0], (Long) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_len}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static long businessCalendarLen(BusinessCalendar handle) {
        final Object[] r = Native.call("business_calendar_len", handle);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_is_empty}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static boolean businessCalendarIsEmpty(BusinessCalendar handle) {
        final Object[] r = Native.call("business_calendar_is_empty", handle);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_list}.
     *
     * @param handle the C argument {@code handle}
     * @param year the C argument {@code year}
     * @return the output {@code text}
     */
    public static String businessCalendarList(BusinessCalendar handle, long year) {
        final Object[] r = Native.call("business_calendar_list", handle, year);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_labels_on}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @return the output {@code text}
     */
    public static String businessCalendarLabelsOn(BusinessCalendar handle, DateTime value) {
        final Object[] r = Native.call("business_calendar_labels_on", handle, value);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_is_working_day}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @return the output {@code out}
     */
    public static boolean businessCalendarIsWorkingDay(BusinessCalendar handle, DateTime value) {
        final Object[] r = Native.call("business_calendar_is_working_day", handle, value);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_is_working_moment}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param checkTime the C argument {@code check_time}
     * @return the output {@code out}
     */
    public static boolean businessCalendarIsWorkingMoment(BusinessCalendar handle, DateTime value, int checkTime) {
        final Object[] r = Native.call("business_calendar_is_working_moment", handle, value, checkTime);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_next}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param offset the C argument {@code offset}
     * @param checkTime the C argument {@code check_time}
     * @return the output {@code out}
     */
    public static DateTime businessCalendarNext(BusinessCalendar handle, DateTime value, long offset, int checkTime) {
        final Object[] r = Native.call("business_calendar_next", handle, value, offset, checkTime);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_previous}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param offset the C argument {@code offset}
     * @param checkTime the C argument {@code check_time}
     * @return the output {@code out}
     */
    public static DateTime businessCalendarPrevious(BusinessCalendar handle, DateTime value, long offset, int checkTime) {
        final Object[] r = Native.call("business_calendar_previous", handle, value, offset, checkTime);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_business_calendar_nearest}.
     *
     * @param handle the C argument {@code handle}
     * @param value the C argument {@code value}
     * @param later the C argument {@code later}
     * @return the output {@code out}
     */
    public static DateTime businessCalendarNearest(BusinessCalendar handle, DateTime value, int later) {
        final Object[] r = Native.call("business_calendar_nearest", handle, value, later);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_error_error_from_code}.
     *
     * @param code the C argument {@code code}
     * @return the output {@code out}
     */
    public static int errorErrorFromCode(String code) {
        final Object[] r = Native.call("error_error_from_code", code);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_encoding_is_known}.
     *
     * @param name the C argument {@code name}
     * @return the output {@code out}
     */
    public static boolean encodingIsKnown(String name) {
        final Object[] r = Native.call("encoding_is_known", name);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_encoding_decode}.
     *
     * @param name the C argument {@code name}
     * @param bytes the C argument {@code bytes}
     * @return the output {@code text}
     */
    public static String encodingDecode(String name, String bytes) {
        final Object[] r = Native.call("encoding_decode", name, bytes);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_encoding_auto_candidates}.
     *
     * @param language the C argument {@code language}
     * @return the output {@code text}
     */
    public static String encodingAutoCandidates(String language) {
        final Object[] r = Native.call("encoding_auto_candidates", language);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_language_wordtable_month_of}.
     *
     * @param language the C argument {@code language}
     * @param word the C argument {@code word}
     * @return the output {@code out}
     */
    public static long languageWordtableMonthOf(String language, String word) {
        final Object[] r = Native.call("language_wordtable_month_of", language, word);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_language_wordtable_weekday_of}.
     *
     * @param language the C argument {@code language}
     * @param word the C argument {@code word}
     * @return the output {@code out}
     */
    public static long languageWordtableWeekdayOf(String language, String word) {
        final Object[] r = Native.call("language_wordtable_weekday_of", language, word);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_language_wordtable_ordinal}.
     *
     * @param language the C argument {@code language}
     * @param number the C argument {@code number}
     * @return the output {@code text}
     */
    public static String languageWordtableOrdinal(String language, long number) {
        final Object[] r = Native.call("language_wordtable_ordinal", language, number);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_language_wordtable_to_english}.
     *
     * @param language the C argument {@code language}
     * @param text the C argument {@code text}
     * @param names the C argument {@code names}
     * @return the output {@code text}
     */
    public static String languageWordtableToEnglish(String language, String text, int names) {
        final Object[] r = Native.call("language_wordtable_to_english", language, text, names);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_navigation_weekday_from_text}.
     *
     * @param language the C argument {@code language}
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static long navigationWeekdayFromText(String language, String text) {
        final Object[] r = Native.call("navigation_weekday_from_text", language, text);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_navigation_utc_seconds}.
     *
     * @param zone the C argument {@code zone}
     * @param local the C argument {@code local}
     * @return the output {@code out}
     */
    public static long navigationUtcSeconds(String zone, DateTime local) {
        final Object[] r = Native.call("navigation_utc_seconds", zone, local);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_supplied_date_text_flags}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static int suppliedDateTextFlags(String text) {
        final Object[] r = Native.call("supplied_date_text_flags", text);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_supplied_time_text_flags}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static int suppliedTimeTextFlags(String text) {
        final Object[] r = Native.call("supplied_time_text_flags", text);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_parse_short_year}.
     *
     * @param twoDigits the C argument {@code two_digits}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @param currentYear the C argument {@code current_year}
     * @return the output {@code out}
     */
    public static long parseShortYear(long twoDigits, int ruleKind, int ruleN, long currentYear) {
        final Object[] r = Native.call("parse_short_year", twoDigits, ruleKind, ruleN, currentYear);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_parse_parse_iso_date}.
     *
     * @param text the C argument {@code text}
     * @param today the C argument {@code today}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @return the output {@code out}
     */
    public static DateTime parseParseIsoDate(String text, DateTime today, int ruleKind, int ruleN) {
        final Object[] r = Native.call("parse_parse_iso_date", text, today, ruleKind, ruleN);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_parse_parse_iso_date}.
     *
     * The present time is the clock of the system (UTC, whole seconds).
     *
     * @param text the C argument {@code text}
     * @param ruleKind the C argument {@code rule_kind}
     * @param ruleN the C argument {@code rule_n}
     * @return the output {@code out}
     */
    public static DateTime parseParseIsoDate(String text, int ruleKind, int ruleN) {
        return parseParseIsoDate(text, Native.clock(), ruleKind, ruleN);
    }

    /**
     * Calls the C function {@code rm_datelogic_parse_text_read_time_text}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static long parseTextReadTimeText(String text) {
        final Object[] r = Native.call("parse_text_read_time_text", text);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_pattern_parse_with_pattern}.
     *
     * @param handle the C argument {@code handle}
     * @param pattern the C argument {@code pattern}
     * @param text the C argument {@code text}
     * @return the outputs of the C function
     */
    public static PatternParseWithPatternResult patternParseWithPattern(Settings handle, String pattern, String text) {
        final Object[] r = Native.call("pattern_parse_with_pattern", handle, pattern, text);
        return new PatternParseWithPatternResult((Long) r[0], (Long) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_frequency_text}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code text}
     */
    public static String recurrenceRecurrenceFrequencyText(Recurrence handle) {
        final Object[] r = Native.call("recurrence_recurrence_frequency_text", handle);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_describe}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code text}
     */
    public static String recurrenceRecurrenceDescribe(Recurrence handle) {
        final Object[] r = Native.call("recurrence_recurrence_describe", handle);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_modifier_text}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code text}
     */
    public static String recurrenceRecurrenceModifierText(Recurrence handle) {
        final Object[] r = Native.call("recurrence_recurrence_modifier_text", handle);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_nth}.
     *
     * @param handle the C argument {@code handle}
     * @param settings the C argument {@code settings}
     * @param now the C argument {@code now}
     * @param n the C argument {@code n}
     * @return the outputs of the C function
     */
    public static RecurrenceRecurrenceNthResult recurrenceRecurrenceNth(Recurrence handle, Settings settings, DateTime now, long n) {
        final Object[] r = Native.call("recurrence_recurrence_nth", handle, settings, now, n);
        return new RecurrenceRecurrenceNthResult((DateTime) r[0], (Boolean) r[1]);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_recurrence_nth}.
     *
     * The present time is the clock of the system (UTC, whole seconds).
     *
     * @param handle the C argument {@code handle}
     * @param settings the C argument {@code settings}
     * @param n the C argument {@code n}
     * @return the outputs of the C function
     */
    public static RecurrenceRecurrenceNthResult recurrenceRecurrenceNth(Recurrence handle, Settings settings, long n) {
        return recurrenceRecurrenceNth(handle, settings, Native.clock(), n);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_frequency_parse}.
     *
     * @param text the C argument {@code text}
     */
    public static void recurrenceFrequencyParse(String text) {
        final Object[] r = Native.call("recurrence_frequency_parse", text);
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_frequency_text}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code text}
     */
    public static String recurrenceFrequencyText(String text) {
        final Object[] r = Native.call("recurrence_frequency_text", text);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_frequency_is_fixed_date}.
     *
     * @param text the C argument {@code text}
     * @return the output {@code out}
     */
    public static boolean recurrenceFrequencyIsFixedDate(String text) {
        final Object[] r = Native.call("recurrence_frequency_is_fixed_date", text);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_recurrence_shown}.
     *
     * @param value the C argument {@code value}
     * @return the output {@code text}
     */
    public static String recurrenceShown(DateTime value) {
        final Object[] r = Native.call("recurrence_shown", value);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_get}.
     *
     * @param handle the C argument {@code handle}
     * @param name the C argument {@code name}
     * @return the output {@code text}
     */
    public static String settingsContextGet(Settings handle, String name) {
        final Object[] r = Native.call("settings_context_get", handle, name);
        return (String) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_first_weekday}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static int settingsContextFirstWeekday(Settings handle) {
        final Object[] r = Native.call("settings_context_first_weekday", handle);
        return (Integer) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_us_order}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static boolean settingsContextUsOrder(Settings handle) {
        final Object[] r = Native.call("settings_context_us_order", handle);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_all_hours}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static boolean settingsContextAllHours(Settings handle) {
        final Object[] r = Native.call("settings_context_all_hours", handle);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_settings_context_nearest_prefers_later}.
     *
     * @param handle the C argument {@code handle}
     * @return the output {@code out}
     */
    public static boolean settingsContextNearestPrefersLater(Settings handle) {
        final Object[] r = Native.call("settings_context_nearest_prefers_later", handle);
        return (Boolean) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_zone_events_seconds_of}.
     *
     * @param value the C argument {@code value}
     * @return the output {@code out}
     */
    public static long zoneEventsSecondsOf(DateTime value) {
        final Object[] r = Native.call("zone_events_seconds_of", value);
        return (Long) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_zone_events_fields_from}.
     *
     * @param seconds the C argument {@code seconds}
     * @return the output {@code out}
     */
    public static DateTime zoneEventsFieldsFrom(long seconds) {
        final Object[] r = Native.call("zone_events_fields_from", seconds);
        return (DateTime) r[0];
    }

    /**
     * Calls the C function {@code rm_datelogic_text_session_shown}.
     *
     * @param value the C argument {@code value}
     * @return the output {@code text}
     */
    public static String textSessionShown(DateTime value) {
        final Object[] r = Native.call("text_session_shown", value);
        return (String) r[0];
    }
}
