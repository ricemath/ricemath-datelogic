      * Working storage for the arguments of the calendar functions.
      * Whole numbers are int64 (BINARY-DOUBLE); flags are int32.
       01  RM-ARGS.
           05  RM-YEAR      BINARY-DOUBLE SIGNED VALUE 0.
           05  RM-MONTH     BINARY-DOUBLE SIGNED VALUE 0.
           05  RM-DAY       BINARY-DOUBLE SIGNED VALUE 0.
           05  RM-NUMBER    BINARY-DOUBLE SIGNED VALUE 0.
           05  RM-RESULT    BINARY-DOUBLE SIGNED VALUE 0.
           05  RM-FLAG      BINARY-LONG SIGNED VALUE 0.
           05  RM-STATUS    BINARY-LONG SIGNED VALUE 0.
