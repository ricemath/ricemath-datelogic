package com.ricemath.datelogic;

import java.lang.foreign.MemorySegment;

/** A business calendar: the holidays and the working week of the settings at a given time. */
public final class BusinessCalendar extends Handle {
    BusinessCalendar(MemorySegment segment) {
        super(segment);
    }

    @Override
    String freeName() {
        return "business_calendar_free";
    }
}
