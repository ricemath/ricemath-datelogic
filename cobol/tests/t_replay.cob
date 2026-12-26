      * Scenario replay: for each date of the scenarios of spec/features/
      * call six calendar functions and compare with the Rust result.
      * The data file (first argument) is written by
      * tools/cobol_replay_data.py. Exit code 1 on a difference, or on
      * fewer than 300 scenarios.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T-REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT DATA-FILE ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  DATA-FILE.
       01  DATA-REC.
           05  R-YEAR        PIC 9(4).
           05  R-MONTH       PIC 9(2).
           05  R-DAY         PIC 9(2).
           05  R-HOUR        PIC 9(2).
           05  R-MINUTE      PIC 9(2).
           05  R-SECOND      PIC 9(2).
           05  R-EXPECT OCCURS 6 TIMES.
               10  R-FLAG    PIC 9.
               10  R-VALUE   PIC S9(15) SIGN LEADING SEPARATE.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmargs.
       COPY rmdetail REPLACING ==:P:== BY ==WS-DET==.
       COPY rmdtime REPLACING ==:P:== BY ==WS-DT==.
       01  WS-PATH           PIC X(256).
       01  WS-EOF            PIC 9 VALUE 0.
       01  WS-COUNT          PIC 9(6) VALUE 0.
       01  WS-BAD            PIC 9(6) VALUE 0.
       01  WS-I              PIC 9.
       01  WS-GOT-FLAG       PIC 9.
       01  WS-GOT-VALUE      BINARY-DOUBLE SIGNED.
       01  WS-FLAG32         BINARY-LONG SIGNED.
       01  WS-EXP-VALUE      BINARY-DOUBLE SIGNED.
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           OPEN INPUT DATA-FILE
           PERFORM UNTIL WS-EOF = 1
               READ DATA-FILE
                   AT END MOVE 1 TO WS-EOF
                   NOT AT END PERFORM ONE-DATE
               END-READ
           END-PERFORM
           CLOSE DATA-FILE
           DISPLAY "replay: " WS-COUNT " scenarios, " WS-BAD
               " differences"
           IF WS-COUNT < 300 OR WS-BAD > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-DATE.
           ADD 1 TO WS-COUNT
           MOVE R-YEAR TO RM-YEAR WS-DT-YEAR
           MOVE R-MONTH TO RM-MONTH WS-DT-MONTH
           MOVE R-DAY TO RM-DAY WS-DT-DAY
           MOVE R-HOUR TO WS-DT-HOUR
           MOVE R-MINUTE TO WS-DT-MINUTE
           MOVE R-SECOND TO WS-DT-SECOND
           MOVE 1 TO WS-I
           CALL "rm_datelogic_calendar_is_leap_year" USING
               BY VALUE RM-YEAR BY REFERENCE WS-FLAG32
               BY REFERENCE WS-DET RETURNING RM-STATUS
           MOVE WS-FLAG32 TO WS-GOT-VALUE
           PERFORM CHECK-ONE
           MOVE 2 TO WS-I
           CALL "rm_datelogic_calendar_days_in_month" USING
               BY VALUE RM-YEAR BY VALUE RM-MONTH
               BY REFERENCE WS-GOT-VALUE
               BY REFERENCE WS-DET RETURNING RM-STATUS
           PERFORM CHECK-ONE
           MOVE 3 TO WS-I
           CALL "rm_datelogic_calendar_weekday" USING
               BY VALUE RM-YEAR BY VALUE RM-MONTH BY VALUE RM-DAY
               BY REFERENCE WS-GOT-VALUE
               BY REFERENCE WS-DET RETURNING RM-STATUS
           PERFORM CHECK-ONE
           MOVE 4 TO WS-I
           CALL "rm_datelogic_calendar_day_number" USING
               BY VALUE RM-YEAR BY VALUE RM-MONTH BY VALUE RM-DAY
               BY REFERENCE WS-GOT-VALUE
               BY REFERENCE WS-DET RETURNING RM-STATUS
           PERFORM CHECK-ONE
           MOVE 5 TO WS-I
           CALL "rm_datelogic_calendar_epoch_seconds" USING
               BY REFERENCE WS-DT BY REFERENCE WS-GOT-VALUE
               BY REFERENCE WS-DET RETURNING RM-STATUS
           PERFORM CHECK-ONE
           MOVE 6 TO WS-I
           CALL "rm_datelogic_calendar_is_valid_date_time" USING
               BY REFERENCE WS-DT BY REFERENCE WS-FLAG32
               BY REFERENCE WS-DET RETURNING RM-STATUS
           MOVE WS-FLAG32 TO WS-GOT-VALUE
           PERFORM CHECK-ONE.
      * A status other than 0 is "not completed", as in the adapter.
       CHECK-ONE.
           IF RM-STATUS = RM-OK
               MOVE 1 TO WS-GOT-FLAG
           ELSE
               MOVE 0 TO WS-GOT-FLAG
               MOVE 0 TO WS-GOT-VALUE
           END-IF
           MOVE R-VALUE (WS-I) TO WS-EXP-VALUE
           IF WS-GOT-FLAG NOT = R-FLAG (WS-I)
               ADD 1 TO WS-BAD
               DISPLAY "difference: " R-YEAR "-" R-MONTH "-" R-DAY
                   " function " WS-I
           ELSE
               IF WS-GOT-FLAG = 1 AND WS-GOT-VALUE NOT = WS-EXP-VALUE
                   ADD 1 TO WS-BAD
                   DISPLAY "difference: " R-YEAR "-" R-MONTH "-"
                       R-DAY " function " WS-I " " WS-GOT-VALUE
                       " " WS-EXP-VALUE
               END-IF
           END-IF.
