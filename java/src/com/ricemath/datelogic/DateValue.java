package com.ricemath.datelogic;

import java.lang.foreign.MemorySegment;

/** A date value: a zone and an instant. */
public final class DateValue extends Handle {
    DateValue(MemorySegment segment) {
        super(segment);
    }

    @Override
    String freeName() {
        return "date_set_datevalue_free";
    }
}
