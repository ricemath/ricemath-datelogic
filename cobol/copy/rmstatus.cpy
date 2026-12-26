      * Status codes of the C library (capi/include/ricemath_datelogic.h).
      * Each function gives one of these numbers in RETURNING.
       01  RM-STATUS-CODES.
           05  RM-OK                  BINARY-LONG VALUE 0.
           05  RM-NULL-POINTER        BINARY-LONG VALUE 1.
           05  RM-INVALID-UTF8        BINARY-LONG VALUE 2.
           05  RM-BUFFER-TOO-SMALL    BINARY-LONG VALUE 3.
           05  RM-ERROR               BINARY-LONG VALUE 4.
           05  RM-PANIC               BINARY-LONG VALUE 5.
