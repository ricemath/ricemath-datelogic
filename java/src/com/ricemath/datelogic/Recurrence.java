package com.ricemath.datelogic;

import java.lang.foreign.MemorySegment;

/** A recurrence: a frequency, an anchor and bounds. */
public final class Recurrence extends Handle {
    Recurrence(MemorySegment segment) {
        super(segment);
    }

    @Override
    String freeName() {
        return "recurrence_recurrence_free";
    }
}
