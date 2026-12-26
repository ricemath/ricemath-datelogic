package com.ricemath.datelogic;

import java.lang.foreign.MemorySegment;
import java.time.LocalDate;
import java.time.LocalTime;
import java.util.Map;

/** Settings: language, date order, holidays and working day. */
public final class Settings extends Handle {
    Settings(MemorySegment segment) {
        super(segment);
    }

    @Override
    String freeName() {
        return "settings_context_free";
    }

    /**
     * Makes settings in the way of Java. Each argument may be null; then the library keeps its default.
     *
     * @param language the language name, for example {@code "de"}
     * @param usOrder true for month before day in a number date
     * @param holidays a map from a date to the name of the holiday
     * @param workStart the start of the working day
     * @param workEnd the end of the working day
     * @return the new settings; close them when done
     */
    public static Settings of(String language, Boolean usOrder, Map<LocalDate, String> holidays,
            LocalTime workStart, LocalTime workEnd) {
        final Settings s = Datelogic.settingsContextNew();
        try {
            if (language != null) {
                Datelogic.settingsSetLanguage(s, language);
            }
            if (usOrder != null) {
                Datelogic.settingsSetDateOrder(s, usOrder ? 1 : 0);
            }
            if (holidays != null) {
                for (Map.Entry<LocalDate, String> e : holidays.entrySet()) {
                    Datelogic.settingsContextAddHoliday(s, e.getKey().toString(), e.getValue());
                }
            }
            if (workStart != null && workEnd != null) {
                Datelogic.settingsSetWorkingDay(s, workStart.toSecondOfDay(), workEnd.toSecondOfDay());
            }
            return s;
        } catch (RuntimeException e) {
            s.close();
            throw e;
        }
    }
}
