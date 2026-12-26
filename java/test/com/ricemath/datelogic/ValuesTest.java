package com.ricemath.datelogic;

import java.time.Duration;
import java.time.LocalDate;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;

/** Conversions to and from java.time, the clock of the system, and the example values of the page. */
public final class ValuesTest {
    private ValuesTest() {}

    /**
     * Runs the test.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        final ZonedDateTime day = ZonedDateTime.of(2040, 3, 7, 16, 5, 9, 0, ZoneOffset.ofHours(2));
        Support.equal(day, DateTime.of(day).toZonedDateTime(), "ZonedDateTime round trip");
        Support.equal(LocalDate.of(2040, 2, 29), DateTime.of(LocalDate.of(2040, 2, 29)).toLocalDate(), "LocalDate");
        Support.equal(Duration.ofSeconds(90061), Difference.of(Duration.ofSeconds(90061)).toDuration(), "Duration");
        Support.rejected(() -> DateTime.of(day.withNano(5)), "nanosecond");
        Support.rejected(() -> Difference.of(Duration.ofSeconds(-1)), "negative duration");
        Support.rejected(() -> new Difference(0, 1, 0, 0, 0, 0, 0).toDuration(), "months in a Duration");
        Support.rejected(() -> new DateTime(2040, 13, 1).toZonedDateTime(), "month 13");
        Support.equal(2214749109L, Datelogic.calendarEpochSeconds(Datelogic.calendarCivilFromEpoch(2214749109L)), "epoch");
        final DateTime later = Datelogic.arithmeticAddFields(DateTime.of(day.withZoneSameInstant(ZoneOffset.UTC)),
                new Difference(0, 0, 0, 1, 0, 0, 0), 0);
        Support.equal(8, later.day(), "one day later");
        try (Settings settings = Settings.of("en", null, null, null, null)) {
            final DateTime value = Datelogic.parseParseDateText(settings, "March 7");
            Support.equal(ZonedDateTime.now(ZoneOffset.UTC).getYear(), (int) value.year(), "clock of the system");
        }
        final DateTime wide = new DateTime(2040, 1, 1, 0, 0, 0, 90000, 0);
        Support.rejected(wide::toZonedDateTime, "an offset of more than a day is not a ZonedDateTime");
        Support.check(Datelogic.calendarIsValidDateTime(new DateTime(12000, 2, 29)), "wide year");
        System.out.println("ValuesTest: ok");
    }
}
