package com.ricemath.datelogic;

/** A call that the library rejects. It has a kind, the name of the argument and a reason. */
public final class DatelogicException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The status: {@code error}, {@code invalid-argument}, {@code null-pointer}, {@code closed} and others. */
    private final String kind;
    /** The name of the argument that caused the error, or null. */
    private final String argument;
    /** The code of the typed error, for example {@code parse/empty}, or a short word. */
    private final String reason;

    /**
     * Makes an error.
     *
     * @param kind the status name
     * @param argument the argument name, or null
     * @param reason the error code
     */
    public DatelogicException(String kind, String argument, String reason) {
        super(kind + ": argument " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * Gives the kind.
     *
     * @return the status name
     */
    public String kind() {
        return kind;
    }

    /**
     * Gives the argument.
     *
     * @return the name of the argument, or null when no one argument caused the error
     */
    public String argument() {
        return argument;
    }

    /**
     * Gives the reason.
     *
     * @return the error code
     */
    public String reason() {
        return reason;
    }
}
