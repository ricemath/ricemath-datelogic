      * Known values of calendar and text functions, and the error
      * detail of rejected input. Exit code 1 on a wrong value.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T-FUNCTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmargs.
       COPY rmdetail REPLACING ==:P:== BY ==DET==.
       COPY rmdtime REPLACING ==:P:== BY ==DT==.
       COPY rmtext REPLACING ==:P:== BY ==TXT==.
       01  WS-BAD        PIC 9(4) VALUE 0.
       01  WS-CHECKS     PIC 9(4) VALUE 0.
       01  WS-WANT       BINARY-DOUBLE SIGNED.
       01  WS-WANT-ST    BINARY-LONG SIGNED.
       01  WS-SKIP       PIC 9 VALUE 0.
       01  WS-LABEL      PIC X(24).
       01  WS-EPOCH      BINARY-DOUBLE SIGNED.
       01  WS-TWELVE.
           05  WS-MONTH-LEN OCCURS 12 TIMES BINARY-LONG UNSIGNED.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE "leap 2040" TO WS-LABEL
           CALL "rm_datelogic_calendar_is_leap_year" USING
               BY VALUE 2040 BY REFERENCE RM-FLAG BY REFERENCE DET
               RETURNING RM-STATUS
           MOVE RM-FLAG TO RM-RESULT
           MOVE 1 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "leap 2100" TO WS-LABEL
           CALL "rm_datelogic_calendar_is_leap_year" USING
               BY VALUE 2100 BY REFERENCE RM-FLAG BY REFERENCE DET
               RETURNING RM-STATUS
           MOVE RM-FLAG TO RM-RESULT
           MOVE 0 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "days in 2040" TO WS-LABEL
           CALL "rm_datelogic_calendar_days_in_year" USING
               BY VALUE 2040 BY REFERENCE RM-RESULT BY REFERENCE DET
               RETURNING RM-STATUS
           MOVE 366 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "days in 2040-02" TO WS-LABEL
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE 2040 BY VALUE 2 BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           MOVE 29 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "weekday 2040-02-29" TO WS-LABEL
           CALL "rm_datelogic_calendar_weekday" USING
               BY VALUE 2040 BY VALUE 2 BY VALUE 29
               BY REFERENCE RM-RESULT BY REFERENCE DET
               RETURNING RM-STATUS
           MOVE 3 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "day of year 2040-12-31" TO WS-LABEL
           CALL "rm_datelogic_calendar_day_of_year" USING
               BY VALUE 2040 BY VALUE 12 BY VALUE 31
               BY REFERENCE RM-RESULT BY REFERENCE DET
               RETURNING RM-STATUS
           MOVE 366 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "short year 99" TO WS-LABEL
           CALL "rm_datelogic_calendar_expand_short_year" USING
               BY VALUE 99 BY VALUE 2040 BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           MOVE 1999 TO WS-WANT
           PERFORM CHECK-VALUE
      * The epoch of 1970-01-01 is 0; it goes back to the same date.
           MOVE "epoch of 1970-01-02" TO WS-LABEL
           MOVE 1970 TO DT-YEAR
           MOVE 1 TO DT-MONTH
           MOVE 2 TO DT-DAY
           CALL "rm_datelogic_calendar_epoch_seconds" USING
               BY REFERENCE DT BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           MOVE 86400 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "civil from epoch" TO WS-LABEL
           CALL "rm_datelogic_calendar_civil_from_epoch" USING
               BY VALUE 951782400 BY REFERENCE DT BY REFERENCE DET
               RETURNING RM-STATUS
           COMPUTE RM-RESULT = DT-YEAR * 10000 + DT-MONTH * 100
               + DT-DAY
           MOVE 20000229 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "days in all months" TO WS-LABEL
           CALL "rm_datelogic_calendar_days_in_all_months" USING
               BY VALUE 2040 BY REFERENCE WS-TWELVE BY REFERENCE DET
               RETURNING RM-STATUS
           MOVE WS-MONTH-LEN (2) TO RM-RESULT
           MOVE 29 TO WS-WANT
           PERFORM CHECK-VALUE
      * Text out: format a date, and a buffer that is too small.
           MOVE "shown text length" TO WS-LABEL
           MOVE 2040 TO DT-YEAR
           MOVE 2 TO DT-MONTH
           MOVE 29 TO DT-DAY
           CALL "rm_datelogic_instant_format_shown_utc" USING
               BY REFERENCE DT BY REFERENCE TXT-TEXT
               BY VALUE TXT-CAP BY REFERENCE TXT-NEEDED
               BY REFERENCE DET RETURNING RM-STATUS
           MOVE TXT-NEEDED TO RM-RESULT
           MOVE 27 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "small buffer" TO WS-LABEL
           MOVE RM-BUFFER-TOO-SMALL TO WS-WANT-ST
           MOVE 5 TO TXT-CAP
           CALL "rm_datelogic_instant_format_shown_utc" USING
               BY REFERENCE DT BY REFERENCE TXT-TEXT
               BY VALUE TXT-CAP BY REFERENCE TXT-NEEDED
               BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK-STATUS
           MOVE 27 TO RM-RESULT
           MOVE TXT-NEEDED TO WS-WANT
           PERFORM CHECK-VALUE
      * Text in: read it back.
           MOVE "parse shown text" TO WS-LABEL
           MOVE "2041-03-04 05:06:07 Etc/UTC" TO TXT-TEXT
           MOVE 27 TO TXT-LEN
           CALL "rm_datelogic_instant_parse_shown_utc" USING
               BY REFERENCE TXT-TEXT BY VALUE TXT-LEN
               BY REFERENCE DT BY REFERENCE DET RETURNING RM-STATUS
           COMPUTE RM-RESULT = DT-YEAR * 1000000 + DT-MONTH * 10000
               + DT-DAY * 100 + DT-HOUR
           MOVE 2041030405 TO WS-WANT
           PERFORM CHECK-VALUE
      * Rejected input: the caller gets kind and argument; no stop.
           MOVE "month 13" TO WS-LABEL
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE 2040 BY VALUE 13 BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           MOVE RM-ERROR TO WS-WANT-ST
           PERFORM CHECK-STATUS
           MOVE DET-KIND TO RM-RESULT
           MOVE RM-ERROR TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "bad UTF-8 text" TO WS-LABEL
           MOVE X"FF" TO TXT-TEXT (1:1)
           MOVE 1 TO TXT-LEN
           CALL "rm_datelogic_instant_parse_shown_utc" USING
               BY REFERENCE TXT-TEXT BY VALUE TXT-LEN
               BY REFERENCE DT BY REFERENCE DET RETURNING RM-STATUS
           MOVE RM-INVALID-UTF8 TO WS-WANT-ST
           PERFORM CHECK-STATUS
           MOVE DET-ARG TO RM-RESULT
           MOVE 0 TO WS-WANT
           PERFORM CHECK-VALUE
           MOVE "bad shown text" TO WS-LABEL
           MOVE "not a date" TO TXT-TEXT
           MOVE 10 TO TXT-LEN
           CALL "rm_datelogic_instant_parse_shown_utc" USING
               BY REFERENCE TXT-TEXT BY VALUE TXT-LEN
               BY REFERENCE DT BY REFERENCE DET RETURNING RM-STATUS
           MOVE RM-ERROR TO WS-WANT-ST
           PERFORM CHECK-STATUS
      * The next call after an error works.
           MOVE "call after error" TO WS-LABEL
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE 2041 BY VALUE 2 BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           MOVE 28 TO WS-WANT
           PERFORM CHECK-VALUE
           DISPLAY "functions: " WS-CHECKS " checks, " WS-BAD
               " wrong"
           IF WS-BAD > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       CHECK-VALUE.
           ADD 1 TO WS-CHECKS
           IF RM-STATUS NOT = RM-OK AND WS-SKIP = 0
               ADD 1 TO WS-BAD
               DISPLAY "wrong: " WS-LABEL " status " RM-STATUS
           ELSE
               IF RM-RESULT NOT = WS-WANT
                   ADD 1 TO WS-BAD
                   DISPLAY "wrong: " WS-LABEL " got " RM-RESULT
                       " want " WS-WANT
               END-IF
           END-IF
           MOVE 0 TO WS-SKIP.
       CHECK-STATUS.
           ADD 1 TO WS-CHECKS
           IF RM-STATUS NOT = WS-WANT-ST
               ADD 1 TO WS-BAD
               DISPLAY "wrong: " WS-LABEL " status " RM-STATUS
                   " want " WS-WANT-ST
           END-IF
           MOVE 1 TO WS-SKIP.
