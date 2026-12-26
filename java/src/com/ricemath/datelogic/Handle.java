package com.ricemath.datelogic;

import java.lang.foreign.MemorySegment;

/** A handle of the C library. {@link #close()} frees it; so does a try-with-resources block. */
public abstract class Handle implements AutoCloseable {
    private volatile MemorySegment segment;

    Handle(MemorySegment segment) {
        this.segment = segment;
    }

    /**
     * Gives the name of the C function that frees this kind of handle, without the prefix.
     *
     * @return the name
     */
    abstract String freeName();

    /** The pointer, or null when the handle is closed. */
    final MemorySegment segment() {
        return segment;
    }

    /** Frees the handle. A second call does nothing. The handle must not be in use in another thread. */
    @Override
    public void close() {
        final MemorySegment s = segment;
        if (s != null) {
            Native.call(freeName(), this);
            segment = null;
        }
    }

    /**
     * Tells if the handle is closed.
     *
     * @return true after {@link #close()}
     */
    public boolean isClosed() {
        return segment == null;
    }
}
