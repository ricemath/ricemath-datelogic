package com.ricemath.datelogic;

import java.time.DateTimeException;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;

/**
 * A date-time of the library: whole seconds, with an offset from UTC.
 *
 * @param year the year (any 64-bit number)
 * @param month the month, 1 to 12
 * @param day the day of the month
 * @param hour the hour
 * @param minute the minute
 * @param second the second
 * @param offsetSeconds the offset from UTC in seconds, 0 for UTC
 * @param zoneIndex the number of the zone, 0 for UTC
 */
public record DateTime(long year, int month, int day, int hour, int minute, int second, int offsetSeconds,
        int zoneIndex) {
    /**
     * Makes a date-time in UTC.
     *
     * @param year the year
     * @param month the month
     * @param day the day
     * @param hour the hour
     * @param minute the minute
     * @param second the second
     */
    public DateTime(long year, int month, int day, int hour, int minute, int second) {
        this(year, month, day, hour, minute, second, 0, 0);
    }

    /**
     * Makes a date at 00:00:00 in UTC.
     *
     * @param year the year
     * @param month the month
     * @param day the day
     */
    public DateTime(long year, int month, int day) {
        this(year, month, day, 0, 0, 0, 0, 0);
    }

    /**
     * Converts a {@link ZonedDateTime}. The library works in whole seconds.
     *
     * @param value the value; its nanosecond must be 0
     * @return the date-time with the offset of the value
     */
    public static DateTime of(ZonedDateTime value) {
        if (value.getNano() != 0) {
            throw new DatelogicException("invalid-argument", "value", "nanosecond-not-zero");
        }
        return new DateTime(value.getYear(), value.getMonthValue(), value.getDayOfMonth(), value.getHour(),
                value.getMinute(), value.getSecond(), value.getOffset().getTotalSeconds(), 0);
    }

    /**
     * Converts a {@link LocalDate } to a date at 00:00:00 in UTC.
     *
     * @param value the date
     * @return the date-time
     */
    public static DateTime of(LocalDate value) {
        return new DateTime(value.getYear(), value.getMonthValue(), value.getDayOfMonth());
    }

    /**
     * Converts to a {@link ZonedDateTime} with the offset of this value.
     *
     * @return the value
     * @throws DatelogicException when Java cannot hold the value (for example year 0 is held, but a second 60 is not)
     */
    public ZonedDateTime toZonedDateTime() {
        try {
            return ZonedDateTime.of(LocalDateTime.of(Math.toIntExact(year), month, day, hour, minute, second),
                    ZoneOffset.ofTotalSeconds(offsetSeconds));
        } catch (ArithmeticException | DateTimeException e) {
            throw new DatelogicException("invalid-argument", "value", "not-representable");
        }
    }

    /**
     * Converts to a {@link LocalDate}; the time and the offset are not used.
     *
     * @return the date
     * @throws DatelogicException when Java cannot hold the date
     */
    public LocalDate toLocalDate() {
        try {
            return LocalDate.of(Math.toIntExact(year), month, day);
        } catch (ArithmeticException | DateTimeException e) {
            throw new DatelogicException("invalid-argument", "value", "not-representable");
        }
    }
}
