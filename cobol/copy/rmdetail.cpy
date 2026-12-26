      * Detail of a status: struct rm_datelogic_detail (3 x int32).
      * KIND is the status, ARG the number (from 0) of the argument that
      * caused it or -1, REASON the number of the typed error or 0.
       01  :P:.
           05  :P:-KIND     BINARY-LONG SIGNED VALUE 0.
           05  :P:-ARG      BINARY-LONG SIGNED VALUE 0.
           05  :P:-REASON   BINARY-LONG SIGNED VALUE 0.
