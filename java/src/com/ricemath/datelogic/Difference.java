package com.ricemath.datelogic;

import java.time.Duration;

/**
 * The seven fields of an interval.
 *
 * @param years the years
 * @param months the months
 * @param weeks the weeks
 * @param days the days
 * @param hours the hours
 * @param minutes the minutes
 * @param seconds the seconds
 */
public record Difference(long years, long months, long weeks, long days, long hours, long minutes,
        long seconds) {
    /**
     * Converts a {@link Duration}. It must not be negative and must have whole seconds.
     *
     * @param value the duration
     * @return the interval in days, hours, minutes and seconds
     */
    public static Difference of(Duration value) {
        if (value.isNegative() || value.getNano() != 0) {
            throw new DatelogicException("invalid-argument", "value", "negative-or-nanosecond");
        }
        return new Difference(0, 0, 0, value.toDays(), value.toHoursPart(), value.toMinutesPart(),
                value.toSecondsPart());
    }

    /**
     * Converts to a {@link Duration}.
     *
     * @return the duration
     * @throws DatelogicException when the interval has years or months, or is too big for a Duration
     */
    public Duration toDuration() {
        if (years != 0 || months != 0) {
            throw new DatelogicException("invalid-argument", "value", "years-or-months");
        }
        try {
            return Duration.ofDays(Math.addExact(Math.multiplyExact(weeks, 7L), days)).plusHours(hours)
                    .plusMinutes(minutes).plusSeconds(seconds);
        } catch (ArithmeticException e) {
            throw new DatelogicException("invalid-argument", "value", "out-of-range");
        }
    }
}
