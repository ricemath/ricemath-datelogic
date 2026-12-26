      * Date-time: struct rm_datelogic_datetime (int64, 7 x int32, 4 bytes
      * of padding at the end). Offset 0 and zone index 0 mean UTC.
       01  :P:.
           05  :P:-YEAR     BINARY-DOUBLE SIGNED VALUE 0.
           05  :P:-MONTH    BINARY-LONG SIGNED VALUE 0.
           05  :P:-DAY      BINARY-LONG SIGNED VALUE 0.
           05  :P:-HOUR     BINARY-LONG SIGNED VALUE 0.
           05  :P:-MINUTE   BINARY-LONG SIGNED VALUE 0.
           05  :P:-SECOND   BINARY-LONG SIGNED VALUE 0.
           05  :P:-OFFSET   BINARY-LONG SIGNED VALUE 0.
           05  :P:-ZONE     BINARY-LONG SIGNED VALUE 0.
           05  FILLER       BINARY-LONG SIGNED VALUE 0.
