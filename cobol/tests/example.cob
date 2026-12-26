      * The complete example of cobol/README.md. The gate compiles, runs
      * and compares it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmargs.
       COPY rmdetail REPLACING ==:P:== BY ==DET==.
       COPY rmdtime REPLACING ==:P:== BY ==TODAY==.
       COPY rmdtime REPLACING ==:P:== BY ==DATE1==.
       COPY rmdtime REPLACING ==:P:== BY ==DATE2==.
       COPY rmdiff REPLACING ==:P:== BY ==STEP==.
       COPY rmtext REPLACING ==:P:== BY ==SHOWN==.
       01  SETTINGS-HANDLE   USAGE POINTER.
       01  WS-WEEKDAY        BINARY-DOUBLE SIGNED.
       01  WS-TEXT           PIC X(12) VALUE "March 7 2040".
       01  WS-LANG           PIC X(2) VALUE "en".
       01  WS-KIND           BINARY-LONG VALUE 2.
       01  WS-SUBTRACT       BINARY-LONG VALUE 0.
       01  WS-LEN            BINARY-C-LONG UNSIGNED.
       PROCEDURE DIVISION.
       MAIN-PARA.
      * The present time is an argument: here 2040-02-29 12:00:00 UTC.
           MOVE 2040 TO TODAY-YEAR
           MOVE 2 TO TODAY-MONTH
           MOVE 29 TO TODAY-DAY
           MOVE 12 TO TODAY-HOUR
           CALL "rm_datelogic_settings_context_new" USING
               BY REFERENCE SETTINGS-HANDLE BY REFERENCE DET
               RETURNING RM-STATUS
           PERFORM CHECK
           MOVE 2 TO WS-LEN
           CALL "rm_datelogic_settings_set_language" USING
               BY VALUE SETTINGS-HANDLE BY REFERENCE WS-LANG
               BY VALUE WS-LEN BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           MOVE 12 TO WS-LEN
           CALL "rm_datelogic_parse_parse_date_text" USING
               BY VALUE SETTINGS-HANDLE BY REFERENCE WS-TEXT
               BY VALUE WS-LEN BY REFERENCE TODAY
               BY REFERENCE DATE1 BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           PERFORM SHOW-DATE1
           MOVE 1 TO STEP-MONTHS
           CALL "rm_datelogic_arithmetic_add_interval" USING
               BY REFERENCE DATE1 BY REFERENCE STEP
               BY VALUE WS-KIND BY VALUE WS-SUBTRACT
               BY REFERENCE DATE2 BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           PERFORM SHOW-DATE2
           CALL "rm_datelogic_calendar_weekday" USING
               BY VALUE TODAY-YEAR BY VALUE 2 BY VALUE 29
               BY REFERENCE WS-WEEKDAY BY REFERENCE DET
               RETURNING RM-STATUS
           PERFORM CHECK
           DISPLAY WS-WEEKDAY
      * An input that the library rejects: month 13.
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE 2040 BY VALUE 13 BY REFERENCE RM-RESULT
               BY REFERENCE DET RETURNING RM-STATUS
           DISPLAY "status " RM-STATUS " kind " DET-KIND
               " argument " DET-ARG
           CALL "rm_datelogic_settings_context_free" USING
               BY VALUE SETTINGS-HANDLE BY REFERENCE DET
               RETURNING RM-STATUS
           STOP RUN.
       SHOW-DATE1.
           CALL "rm_datelogic_instant_format_shown_utc" USING
               BY REFERENCE DATE1 BY REFERENCE SHOWN-TEXT
               BY VALUE SHOWN-CAP BY REFERENCE SHOWN-NEEDED
               BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           DISPLAY SHOWN-TEXT (1:SHOWN-NEEDED).
       SHOW-DATE2.
           CALL "rm_datelogic_instant_format_shown_utc" USING
               BY REFERENCE DATE2 BY REFERENCE SHOWN-TEXT
               BY VALUE SHOWN-CAP BY REFERENCE SHOWN-NEEDED
               BY REFERENCE DET RETURNING RM-STATUS
           PERFORM CHECK
           DISPLAY SHOWN-TEXT (1:SHOWN-NEEDED).
       CHECK.
           IF RM-STATUS NOT = RM-OK
               DISPLAY "error: status " RM-STATUS " argument " DET-ARG
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF.
