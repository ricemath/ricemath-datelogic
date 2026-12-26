      * Written by tools/gen_cobol.py: do not edit.
      * Each C function is called once with null pointers and zeros.
      * The status must be 1 (null pointer, then the argument is a
      * number of an argument of the function) or 4 (typed error),
      * and the kind must be the status.
      * The program goes on after each call.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T-INVALID.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY rmstatus.
       COPY rmdetail REPLACING ==:P:== BY ==DET==.
       01  ZERO-64      BINARY-DOUBLE SIGNED VALUE 0.
       01  ZERO-32      BINARY-LONG SIGNED VALUE 0.
       01  ZERO-SIZE    BINARY-C-LONG UNSIGNED VALUE 0.
       01  ZERO-DBL     COMP-2 VALUE 0.
       01  NULL-PTR     USAGE POINTER VALUE NULL.
       01  WS-STATUS    BINARY-LONG SIGNED VALUE 0.
       01  WS-LIMIT     BINARY-LONG SIGNED VALUE 0.
       01  WS-CALLS     PIC 9(4) VALUE 0.
       01  WS-BAD       PIC 9(4) VALUE 0.
       01  WS-NAME      PIC X(64).
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_is_leap_year"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_is_leap_year"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_days_in_year"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_days_in_year"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_days_in_month"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_days_in_month"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_day_number"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_day_number"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_date_of_day_number"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_date_of_day_number"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_days_in_all_months"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_days_in_all_months"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_expand_short_year"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_expand_short_year"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_date_of_ordinal"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_date_of_ordinal"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_nth_weekday"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_nth_weekday"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_weekday"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_weekday"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_epoch_seconds"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_epoch_seconds"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_civil_from_epoch"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_civil_from_epoch"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_is_valid_date_time"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_is_valid_date_time"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_is_valid_clock"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_is_valid_clock"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_calendar_day_of_year"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_calendar_day_of_year"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_compare_compare_fields"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_compare_compare_fields"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_weeks_in_year"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_week_weeks_in_year"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_week_pair"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_week_week_pair"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_week_start"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_week_week_start"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_add_fields"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_add_fields"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_instant_parse_shown_utc"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_instant_parse_shown_utc"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_instant_format_shown_utc"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_instant_format_shown_utc"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_new"
               TO WS-NAME
           MOVE 2 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_new"
               USING
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_free"
               TO WS-NAME
           MOVE 2 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_free"
               USING
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_set_language"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_set_language"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_set_date_order"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_set_date_order"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_add_holiday"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_add_holiday"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_set_working_day"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_set_working_day"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_parse_parse_date_text"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_parse_parse_date_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_format_render"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_format_render"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_working_step"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_working_step"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-64
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_new"
               TO WS-NAME
           MOVE 2 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_new"
               USING
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_free"
               TO WS-NAME
           MOVE 2 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_free"
               USING
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_set_frequency"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_set_frequency"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_set_anchor"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_set_anchor"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_set_lower"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_set_lower"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_set_upper"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_set_upper"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_dates"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_dates"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_working_is_working_time"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_working_is_working_time"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_working_nearest"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_working_nearest"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_arith_add_business_in"
               TO WS-NAME
           MOVE 10 TO WS-LIMIT
           CALL
               "rm_datelogic_business_arith_add_business_in"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_arith_invert_business_in"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_business_arith_invert_business_in"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_civil_fields"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_civil_fields"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_weekday_name"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_weekday_name"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_weekday_number"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_weekday_number"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_shown"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_shown"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_ordinal_date"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_ordinal_date"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-DBL
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_numbered_day"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_numbered_day"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_numbered_weekday"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_numbered_weekday"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_week_text"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_week_text"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_edge_calendar_week_start_fields"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_edge_calendar_week_start_fields"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_weekonerule_parse"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_week_weekonerule_parse"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_weekrules_week_year_start_number"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_week_weekrules_week_year_start_number"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_weekrules_week_year_start"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_week_weekrules_week_year_start"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_week_weekrules_week_in_calendar_year"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_week_weekrules_week_in_calendar_year"
               USING
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_add_interval"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_add_interval"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_invert_interval"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_invert_interval"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_add_business"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_add_business"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_invert_business"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_invert_business"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_calcmode_from_name"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_calcmode_from_name"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_difference"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_difference"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_check_size"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_check_size"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_range_interrupts"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_range_interrupts"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_arithmetic_civil"
               TO WS-NAME
           MOVE 11 TO WS-LIMIT
           CALL
               "rm_datelogic_arithmetic_civil"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_compare_compare_durations"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_compare_compare_durations"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_compare_compare_texts"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_compare_compare_texts"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_calc_from_name"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_calc_from_name"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_mode_name"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_mode_name"
               USING
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_kind_name"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_kind_name"
               USING
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_kind_from_name"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_kind_from_name"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_field_text"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_field_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_text"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_text_carry"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_text_carry"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_normalized"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_normalized"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_length_seconds"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_length_seconds"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_convert"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_convert"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_combine"
               TO WS-NAME
           MOVE 10 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_combine"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_compare"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_compare"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_render"
               TO WS-NAME
           MOVE 11 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_render"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_render_with"
               TO WS-NAME
           MOVE 13 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_render_with"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE ZERO-32
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_parse"
               TO WS-NAME
           MOVE 12 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_parse"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_interval_interval_parse_words"
               TO WS-NAME
           MOVE 13 TO WS-LIMIT
           CALL
               "rm_datelogic_interval_interval_parse_words"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_from_civil"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_from_civil"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_from_utc"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_from_utc"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_in_zone"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_in_zone"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_with_field"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_with_field"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-64
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_with_field_text"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_with_field_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-64
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_free"
               TO WS-NAME
           MOVE 2 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_free"
               USING
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_zone"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_zone"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_compact"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_compact"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_fields"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_fields"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_utc_fields"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_utc_fields"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_epoch_seconds"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_epoch_seconds"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_date_set_datevalue_fields_in"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_date_set_datevalue_fields_in"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_new"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_new"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_free"
               TO WS-NAME
           MOVE 2 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_free"
               USING
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_hours"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_hours"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_len"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_len"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_is_empty"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_is_empty"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_list"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_list"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_labels_on"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_labels_on"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_is_working_day"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_is_working_day"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_is_working_moment"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_is_working_moment"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_next"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_next"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_previous"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_previous"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_business_calendar_nearest"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_business_calendar_nearest"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_error_error_from_code"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_error_error_from_code"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_encoding_is_known"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_encoding_is_known"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_encoding_decode"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_encoding_decode"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_encoding_auto_candidates"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_encoding_auto_candidates"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_language_wordtable_month_of"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_language_wordtable_month_of"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_language_wordtable_weekday_of"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_language_wordtable_weekday_of"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_language_wordtable_ordinal"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_language_wordtable_ordinal"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_language_wordtable_to_english"
               TO WS-NAME
           MOVE 9 TO WS-LIMIT
           CALL
               "rm_datelogic_language_wordtable_to_english"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_navigation_weekday_from_text"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_navigation_weekday_from_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_navigation_utc_seconds"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_navigation_utc_seconds"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_supplied_date_text_flags"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_supplied_date_text_flags"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_supplied_time_text_flags"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_supplied_time_text_flags"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_parse_short_year"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_parse_short_year"
               USING
               BY VALUE ZERO-64
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_parse_parse_iso_date"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_parse_parse_iso_date"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-32
               BY VALUE ZERO-32
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_parse_text_read_time_text"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_parse_text_read_time_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_pattern_parse_with_pattern"
               TO WS-NAME
           MOVE 8 TO WS-LIMIT
           CALL
               "rm_datelogic_pattern_parse_with_pattern"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_frequency_text"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_frequency_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_describe"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_describe"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_modifier_text"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_modifier_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_recurrence_nth"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_recurrence_nth"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_frequency_parse"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_frequency_parse"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_frequency_text"
               TO WS-NAME
           MOVE 6 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_frequency_text"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_frequency_is_fixed_date"
               TO WS-NAME
           MOVE 4 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_frequency_is_fixed_date"
               USING
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_recurrence_shown"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_recurrence_shown"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_get"
               TO WS-NAME
           MOVE 7 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_get"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_first_weekday"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_first_weekday"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_us_order"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_us_order"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_all_hours"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_all_hours"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_settings_context_nearest_prefers_later"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_settings_context_nearest_prefers_later"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_zone_events_seconds_of"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_zone_events_seconds_of"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_zone_events_fields_from"
               TO WS-NAME
           MOVE 3 TO WS-LIMIT
           CALL
               "rm_datelogic_zone_events_fields_from"
               USING
               BY VALUE ZERO-64
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           MOVE -9 TO DET-ARG
           MOVE "rm_datelogic_text_session_shown"
               TO WS-NAME
           MOVE 5 TO WS-LIMIT
           CALL
               "rm_datelogic_text_session_shown"
               USING
               BY VALUE NULL-PTR
               BY VALUE NULL-PTR
               BY VALUE ZERO-SIZE
               BY VALUE NULL-PTR
               BY REFERENCE DET
               RETURNING WS-STATUS
           PERFORM CHECK-ONE
           DISPLAY "invalid input: " WS-CALLS " functions, " WS-BAD
               " wrong"
           IF WS-BAD > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       CHECK-ONE.
           ADD 1 TO WS-CALLS
           IF WS-STATUS = RM-OK OR DET-KIND NOT = WS-STATUS
              OR (WS-STATUS = RM-NULL-POINTER AND
                  (DET-ARG < 0 OR DET-ARG >= WS-LIMIT))
              OR (WS-STATUS NOT = RM-NULL-POINTER AND
                  WS-STATUS NOT = RM-ERROR)
               ADD 1 TO WS-BAD
               DISPLAY "wrong: " WS-NAME " status " WS-STATUS
                   " argument " DET-ARG
           END-IF.
