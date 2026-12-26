      * Text buffer with its length fields. Pass TEXT with BY REFERENCE and
      * LEN with BY VALUE for text in. For text out pass TEXT, CAP (BY
      * VALUE) and NEEDED (BY REFERENCE). LEN, CAP and NEEDED are size_t.
       01  :P:.
           05  :P:-TEXT     PIC X(512) VALUE SPACES.
           05  :P:-LEN      BINARY-C-LONG UNSIGNED VALUE 0.
           05  :P:-CAP      BINARY-C-LONG UNSIGNED VALUE 512.
           05  :P:-NEEDED   BINARY-C-LONG UNSIGNED VALUE 0.
