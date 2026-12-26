       IDENTIFICATION DIVISION.
       PROGRAM-ID. T-PROBE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmargs.
       COPY rmdetail REPLACING ==:P:== BY ==WS-DET==.
       COPY rmdtime REPLACING ==:P:== BY ==WS-DT==.
       PROCEDURE DIVISION.
           MOVE 2040 TO WS-DT-YEAR
           MOVE 2 TO WS-DT-MONTH
           MOVE 29 TO WS-DT-DAY
           CALL "rm_datelogic_calendar_epoch_seconds" USING
               BY REFERENCE WS-DT BY REFERENCE RM-RESULT
               BY REFERENCE WS-DET RETURNING RM-STATUS
           DISPLAY RM-STATUS " " RM-RESULT
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE 2040 BY VALUE 13 BY REFERENCE RM-RESULT
               BY REFERENCE WS-DET RETURNING RM-STATUS
           DISPLAY RM-STATUS " " WS-DET-KIND " " WS-DET-ARG
               " " WS-DET-REASON
           STOP RUN.
