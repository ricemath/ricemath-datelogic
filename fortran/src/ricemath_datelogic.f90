! ricemath_datelogic.f90: Fortran binding of ricemath-datelogic. Written by tools/gen_fortran.py; do not edit.
! The module has no date logic. Each subroutine converts its arguments, calls the C function of the
! same name (prefix rm_datelogic_) and converts the result.
module ricemath_datelogic
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0
  integer, parameter, public :: rm_null_pointer = 1
  integer, parameter, public :: rm_invalid_utf8 = 2
  integer, parameter, public :: rm_buffer_too_small = 3
  integer, parameter, public :: rm_error = 4
  integer, parameter, public :: rm_panic = 5
  integer, parameter, public :: rm_int64 = c_int64_t
  integer, parameter, public :: rm_int32 = c_int32_t

  type, bind(C), public :: rm_datetime
    integer(c_int64_t) :: year = 1
    integer(c_int32_t) :: month = 1
    integer(c_int32_t) :: day = 1
    integer(c_int32_t) :: hour = 0
    integer(c_int32_t) :: minute = 0
    integer(c_int32_t) :: second = 0
    integer(c_int32_t) :: offset_seconds = 0
    integer(c_int32_t) :: zone_index = 0
  end type rm_datetime

  type, bind(C), public :: rm_difference
    integer(c_int64_t) :: years = 0
    integer(c_int64_t) :: months = 0
    integer(c_int64_t) :: weeks = 0
    integer(c_int64_t) :: days = 0
    integer(c_int64_t) :: hours = 0
    integer(c_int64_t) :: minutes = 0
    integer(c_int64_t) :: seconds = 0
  end type rm_difference

  type, bind(C) :: rm_detail
    integer(c_int32_t) :: kind = 0
    integer(c_int32_t) :: argument = -1
    integer(c_int32_t) :: reason = 0
  end type rm_detail

  type, public :: rm_settings
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_settings
  type, public :: rm_recurrence
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_recurrence
  type, public :: rm_datevalue
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_datevalue
  type, public :: rm_business_calendar
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_business_calendar

  character(len=40), parameter :: reasons(*) = [character(len=40) :: 'parse/empty', &
      'parse/unrecognized', 'parse/invalid-date', 'parse/invalid-in-zone', 'parse/unknown-zone', &
      'parse/wrong-weekday', 'parse/weekday-not-allowed', 'parse/two-times', &
      'parse/offset-too-large', 'parse/empty-duration', 'parse/invalid-duration', &
      'parse/non-numeric-field', 'parse/invalid-frequency', 'date-only/empty', &
      'date-only/unrecognized', 'date-only/invalid-date', 'date-only/invalid-in-zone', &
      'time-only/empty', 'time-only/unrecognized', 'time-only/invalid-date', &
      'time-only/invalid-in-zone', 'pattern/empty', 'pattern/unrecognized', &
      'pattern/invalid-date', 'pattern/invalid-in-zone', 'pattern/wrong-weekday', &
      'pattern-error/year-twice', 'pattern-error/month-twice', 'pattern-error/day-twice', &
      'pattern-error/hour-twice', 'pattern-error/minute-twice', 'pattern-error/second-twice', &
      'pattern-error/weekday-twice', 'pattern-error/meridiem-twice', 'pattern-error/zone-twice', &
      'pattern-error/iso-year-twice', 'pattern-error/iso-week-twice', &
      'pattern-error/sunday-year-twice', 'pattern-error/sunday-week-twice', &
      'pattern-error/date-incomplete', 'pattern-error/time-incomplete', &
      'pattern-error/iso-week-incomplete', 'pattern-error/sunday-week-incomplete', &
      'pattern-error/unknown-zone', 'value/no-value', 'convert/unknown-zone', &
      'convert/invalid-in-zone', 'set/invalid-arguments', 'set/invalid-date', &
      'set/invalid-date-argument', 'set/invalid-time-argument', 'set/unknown-field', &
      'set/unknown-option', 'set/unknown-mode', 'set/non-numeric-option', &
      'set/non-numeric-field', 'calculate/unusable-operand', 'modifiers/unknown-modifier', &
      'dates/reversed-range', 'dates/out-of-range', 'dates/search-limit', &
      'occurrence/invalid-start', 'occurrence/invalid-end', 'occurrence/invalid-base']

  interface
    function c_calendar_is_leap_year(year, out, &
      detail) bind(C, name='rm_datelogic_calendar_is_leap_year') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_is_leap_year
    function c_calendar_days_in_year(year, out, &
      detail) bind(C, name='rm_datelogic_calendar_days_in_year') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_days_in_year
    function c_calendar_days_in_month(year, month, out, &
      detail) bind(C, name='rm_datelogic_calendar_days_in_month') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_days_in_month
    function c_calendar_day_number(year, month, day, out, &
      detail) bind(C, name='rm_datelogic_calendar_day_number') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), value :: day
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_day_number
    function c_calendar_date_of_day_number(number, out, &
      detail) bind(C, name='rm_datelogic_calendar_date_of_day_number') result(w_rc)
      import
      integer(c_int64_t), value :: number
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_date_of_day_number
    function c_calendar_days_in_all_months(year, out, &
      detail) bind(C, name='rm_datelogic_calendar_days_in_all_months') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int32_t), intent(out) :: out(*)
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_days_in_all_months
    function c_calendar_expand_short_year(two_digits, current_year, out, &
      detail) bind(C, name='rm_datelogic_calendar_expand_short_year') result(w_rc)
      import
      integer(c_int64_t), value :: two_digits
      integer(c_int64_t), value :: current_year
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_expand_short_year
    function c_calendar_date_of_ordinal(year, ordinal, out_month, out_day, &
      detail) bind(C, name='rm_datelogic_calendar_date_of_ordinal') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: ordinal
      integer(c_int64_t), intent(out) :: out_month
      integer(c_int64_t), intent(out) :: out_day
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_date_of_ordinal
    function c_calendar_nth_weekday(year, n, weekday_number, month, out_found, out, &
      detail) bind(C, name='rm_datelogic_calendar_nth_weekday') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: n
      integer(c_int64_t), value :: weekday_number
      integer(c_int64_t), value :: month
      integer(c_int32_t), intent(out) :: out_found
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_nth_weekday
    function c_calendar_weekday(year, month, day, out, &
      detail) bind(C, name='rm_datelogic_calendar_weekday') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), value :: day
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_weekday
    function c_calendar_epoch_seconds(value, out, &
      detail) bind(C, name='rm_datelogic_calendar_epoch_seconds') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_epoch_seconds
    function c_calendar_civil_from_epoch(seconds, out, &
      detail) bind(C, name='rm_datelogic_calendar_civil_from_epoch') result(w_rc)
      import
      integer(c_int64_t), value :: seconds
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_civil_from_epoch
    function c_calendar_is_valid_date_time(value, out, &
      detail) bind(C, name='rm_datelogic_calendar_is_valid_date_time') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_is_valid_date_time
    function c_calendar_is_valid_clock(hour, minute, second, out, &
      detail) bind(C, name='rm_datelogic_calendar_is_valid_clock') result(w_rc)
      import
      integer(c_int64_t), value :: hour
      integer(c_int64_t), value :: minute
      integer(c_int64_t), value :: second
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_is_valid_clock
    function c_calendar_day_of_year(year, month, day, out, &
      detail) bind(C, name='rm_datelogic_calendar_day_of_year') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), value :: day
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_calendar_day_of_year
    function c_compare_compare_fields(left, left_length, right, right_length, out, &
      detail) bind(C, name='rm_datelogic_compare_compare_fields') result(w_rc)
      import
      integer(c_int64_t), intent(in) :: left(*)
      integer(c_size_t), value :: left_length
      integer(c_int64_t), intent(in) :: right(*)
      integer(c_size_t), value :: right_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_compare_compare_fields
    function c_week_weeks_in_year(first_weekday, rule_kind, rule_n, year, out, &
      detail) bind(C, name='rm_datelogic_week_weeks_in_year') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: year
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_weeks_in_year
    function c_week_week_pair(first_weekday, rule_kind, rule_n, year, month, day, out_week_year, &
      out_week, detail) bind(C, name='rm_datelogic_week_week_pair') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), value :: day
      integer(c_int64_t), intent(out) :: out_week_year
      integer(c_int64_t), intent(out) :: out_week
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_week_pair
    function c_week_week_start(first_weekday, rule_kind, rule_n, week_year, week, out, &
      detail) bind(C, name='rm_datelogic_week_week_start') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: week_year
      integer(c_int64_t), value :: week
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_week_start
    function c_arithmetic_add_fields(value, difference, subtract, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_add_fields') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: subtract
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_add_fields
    function c_instant_parse_shown_utc(text, text_length, out, &
      detail) bind(C, name='rm_datelogic_instant_parse_shown_utc') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_instant_parse_shown_utc
    function c_instant_format_shown_utc(value, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_instant_format_shown_utc') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_instant_format_shown_utc
    function c_settings_context_new(out, &
      detail) bind(C, name='rm_datelogic_settings_context_new') result(w_rc)
      import
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_new
    function c_settings_context_free(handle, &
      detail) bind(C, name='rm_datelogic_settings_context_free') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_free
    function c_settings_set_language(handle, text, text_length, &
      detail) bind(C, name='rm_datelogic_settings_set_language') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_set_language
    function c_settings_set_date_order(handle, us_order, &
      detail) bind(C, name='rm_datelogic_settings_set_date_order') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), value :: us_order
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_set_date_order
    function c_settings_context_add_holiday(handle, date, date_length, name, name_length, &
      detail) bind(C, name='rm_datelogic_settings_context_add_holiday') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: date(*)
      integer(c_size_t), value :: date_length
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_add_holiday
    function c_settings_set_working_day(handle, start_seconds, end_seconds, &
      detail) bind(C, name='rm_datelogic_settings_set_working_day') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), value :: start_seconds
      integer(c_int32_t), value :: end_seconds
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_set_working_day
    function c_parse_parse_date_text(handle, text, text_length, today, out, &
      detail) bind(C, name='rm_datelogic_parse_parse_date_text') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_datetime), intent(in) :: today
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_parse_parse_date_text
    function c_format_render(handle, value, pattern, pattern_length, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_format_render') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      character(kind=c_char), intent(in) :: pattern(*)
      integer(c_size_t), value :: pattern_length
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_format_render
    function c_working_step(handle, value, days, backward, out, &
      detail) bind(C, name='rm_datelogic_working_step') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int64_t), value :: days
      integer(c_int32_t), value :: backward
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_working_step
    function c_recurrence_recurrence_new(out, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_new') result(w_rc)
      import
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_new
    function c_recurrence_recurrence_free(handle, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_free') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_free
    function c_recurrence_recurrence_set_frequency(handle, settings, now, text, text_length, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_set_frequency') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(c_ptr), value :: settings
      type(rm_datetime), intent(in) :: now
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_set_frequency
    function c_recurrence_set_anchor(handle, value, &
      detail) bind(C, name='rm_datelogic_recurrence_set_anchor') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_set_anchor
    function c_recurrence_set_lower(handle, value, &
      detail) bind(C, name='rm_datelogic_recurrence_set_lower') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_set_lower
    function c_recurrence_set_upper(handle, value, &
      detail) bind(C, name='rm_datelogic_recurrence_set_upper') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_set_upper
    function c_recurrence_recurrence_dates(handle, settings, now, low, high, out, capacity, &
      needed, detail) bind(C, name='rm_datelogic_recurrence_recurrence_dates') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(c_ptr), value :: settings
      type(rm_datetime), intent(in) :: now
      type(rm_datetime), intent(in) :: low
      type(rm_datetime), intent(in) :: high
      type(rm_datetime), intent(inout) :: out(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_dates
    function c_working_is_working_time(handle, value, out, &
      detail) bind(C, name='rm_datelogic_working_is_working_time') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_working_is_working_time
    function c_working_nearest(handle, value, later, out, &
      detail) bind(C, name='rm_datelogic_working_nearest') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), value :: later
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_working_nearest
    function c_business_arith_add_business_in(handle, value, difference, kind, subtract, &
      day_start, day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_business_arith_add_business_in') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: subtract
      integer(c_int64_t), value :: day_start
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_arith_add_business_in
    function c_business_arith_invert_business_in(handle, value, difference, kind, day_start, &
      day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_business_arith_invert_business_in') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_start
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_arith_invert_business_in
    function c_edge_calendar_civil_fields(text, text_length, out, &
      detail) bind(C, name='rm_datelogic_edge_calendar_civil_fields') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_civil_fields
    function c_edge_calendar_weekday_name(number, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_edge_calendar_weekday_name') result(w_rc)
      import
      integer(c_int64_t), value :: number
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_weekday_name
    function c_edge_calendar_weekday_number(name, name_length, out, &
      detail) bind(C, name='rm_datelogic_edge_calendar_weekday_number') result(w_rc)
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_weekday_number
    function c_edge_calendar_shown(value, with_clock, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_edge_calendar_shown') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), value :: with_clock
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_shown
    function c_edge_calendar_ordinal_date(year, day, out, found, has_fraction, &
      detail) bind(C, name='rm_datelogic_edge_calendar_ordinal_date') result(w_rc)
      import
      integer(c_int64_t), value :: year
      real(c_double), value :: day
      type(rm_datetime), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      integer(c_int32_t), intent(out) :: has_fraction
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_ordinal_date
    function c_edge_calendar_numbered_day(number, out, found, &
      detail) bind(C, name='rm_datelogic_edge_calendar_numbered_day') result(w_rc)
      import
      integer(c_int64_t), value :: number
      type(rm_datetime), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_numbered_day
    function c_edge_calendar_numbered_weekday(year, month, weekday, occurrence, out, found, &
      detail) bind(C, name='rm_datelogic_edge_calendar_numbered_weekday') result(w_rc)
      import
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), value :: weekday
      integer(c_int64_t), value :: occurrence
      type(rm_datetime), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_numbered_weekday
    function c_edge_calendar_week_text(first_weekday, rule_kind, rule_n, value, buffer, &
      capacity, needed, &
      detail) bind(C, name='rm_datelogic_edge_calendar_week_text') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      type(rm_datetime), intent(in) :: value
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_week_text
    function c_edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week, &
      out, detail) bind(C, name='rm_datelogic_edge_calendar_week_start_fields') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: week
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_edge_calendar_week_start_fields
    function c_week_weekonerule_parse(text, text_length, out_kind, out_n, &
      detail) bind(C, name='rm_datelogic_week_weekonerule_parse') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int32_t), intent(out) :: out_kind
      integer(c_int32_t), intent(out) :: out_n
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_weekonerule_parse
    function c_week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year, &
      out, &
      detail) bind(C, name='rm_datelogic_week_weekrules_week_year_start_number') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: year
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_weekrules_week_year_start_number
    function c_week_weekrules_week_year_start(first_weekday, rule_kind, rule_n, year, out, &
      detail) bind(C, name='rm_datelogic_week_weekrules_week_year_start') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: year
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_weekrules_week_year_start
    function c_week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, &
      month, day, out, &
      detail) bind(C, name='rm_datelogic_week_weekrules_week_in_calendar_year') result(w_rc)
      import
      integer(c_int32_t), value :: first_weekday
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: year
      integer(c_int64_t), value :: month
      integer(c_int64_t), value :: day
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_week_weekrules_week_in_calendar_year
    function c_arithmetic_add_interval(value, difference, kind, subtract, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_add_interval') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: subtract
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_add_interval
    function c_arithmetic_invert_interval(value, difference, kind, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_invert_interval') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_invert_interval
    function c_arithmetic_add_business(value, difference, kind, subtract, day_start, &
      day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_add_business') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: subtract
      integer(c_int64_t), value :: day_start
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_add_business
    function c_arithmetic_invert_business(value, difference, kind, day_start, day_seconds, &
      week_days, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_invert_business') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_start
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_invert_business
    function c_arithmetic_calcmode_from_name(name, name_length, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_calcmode_from_name') result(w_rc)
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_calcmode_from_name
    function c_arithmetic_difference(from, to, calc_mode, day_start, day_seconds, week_days, &
      out, out_mode, detail) bind(C, name='rm_datelogic_arithmetic_difference') result(w_rc)
      import
      type(rm_datetime), intent(in) :: from
      type(rm_datetime), intent(in) :: to
      integer(c_int32_t), value :: calc_mode
      integer(c_int64_t), value :: day_start
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_difference), intent(out) :: out
      integer(c_int32_t), intent(out) :: out_mode
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_difference
    function c_arithmetic_check_size(difference, kind, &
      detail) bind(C, name='rm_datelogic_arithmetic_check_size') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_check_size
    function c_arithmetic_range_interrupts(difference, kind, subtract, out, &
      detail) bind(C, name='rm_datelogic_arithmetic_range_interrupts') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: subtract
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_range_interrupts
    function c_arithmetic_civil(function, function_length, left, left_length, right, &
      right_length, subtract, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_arithmetic_civil') result(w_rc)
      import
      character(kind=c_char), intent(in) :: function(*)
      integer(c_size_t), value :: function_length
      character(kind=c_char), intent(in) :: left(*)
      integer(c_size_t), value :: left_length
      character(kind=c_char), intent(in) :: right(*)
      integer(c_size_t), value :: right_length
      integer(c_int32_t), value :: subtract
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_arithmetic_civil
    function c_compare_compare_durations(left, right, mode, kind, day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_compare_compare_durations') result(w_rc)
      import
      type(rm_difference), intent(in) :: left
      type(rm_difference), intent(in) :: right
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_compare_compare_durations
    function c_compare_compare_texts(left, left_length, right, right_length, settings, out, &
      detail) bind(C, name='rm_datelogic_compare_compare_texts') result(w_rc)
      import
      character(kind=c_char), intent(in) :: left(*)
      integer(c_size_t), value :: left_length
      character(kind=c_char), intent(in) :: right(*)
      integer(c_size_t), value :: right_length
      type(c_ptr), value :: settings
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_compare_compare_texts
    function c_interval_calc_from_name(name, name_length, out, &
      detail) bind(C, name='rm_datelogic_interval_calc_from_name') result(w_rc)
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_calc_from_name
    function c_interval_mode_name(mode, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_mode_name') result(w_rc)
      import
      integer(c_int32_t), value :: mode
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_mode_name
    function c_interval_kind_name(kind, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_kind_name') result(w_rc)
      import
      integer(c_int32_t), value :: kind
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_kind_name
    function c_interval_kind_from_name(name, name_length, out, &
      detail) bind(C, name='rm_datelogic_interval_kind_from_name') result(w_rc)
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_kind_from_name
    function c_interval_interval_field_text(difference, mode, kind, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_interval_field_text') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_field_text
    function c_interval_interval_text(difference, mode, kind, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_interval_text') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_text
    function c_interval_interval_text_carry(difference, mode, kind, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_interval_text_carry') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_text_carry
    function c_interval_interval_normalized(difference, mode, kind, day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_interval_interval_normalized') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_difference), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_normalized
    function c_interval_interval_length_seconds(difference, mode, kind, day_seconds, week_days, &
      out, detail) bind(C, name='rm_datelogic_interval_interval_length_seconds') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_length_seconds
    function c_interval_interval_convert(difference, mode, kind, to_kind, day_seconds, &
      week_days, out, out_kind, &
      detail) bind(C, name='rm_datelogic_interval_interval_convert') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: to_kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_difference), intent(out) :: out
      integer(c_int32_t), intent(out) :: out_kind
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_convert
    function c_interval_interval_combine(left, right, mode, kind, subtract, normalize, &
      day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_interval_interval_combine') result(w_rc)
      import
      type(rm_difference), intent(in) :: left
      type(rm_difference), intent(in) :: right
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      integer(c_int32_t), value :: subtract
      integer(c_int32_t), value :: normalize
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_difference), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_combine
    function c_interval_interval_compare(left, right, mode, kind, day_seconds, week_days, out, &
      detail) bind(C, name='rm_datelogic_interval_interval_compare') result(w_rc)
      import
      type(rm_difference), intent(in) :: left
      type(rm_difference), intent(in) :: right
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_compare
    function c_interval_interval_render(difference, mode, kind, pattern, pattern_length, &
      day_seconds, week_days, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_interval_render') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      character(kind=c_char), intent(in) :: pattern(*)
      integer(c_size_t), value :: pattern_length
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_render
    function c_interval_interval_render_with(difference, mode, kind, pattern, pattern_length, &
      day_seconds, week_days, calc, decimals, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_interval_interval_render_with') result(w_rc)
      import
      type(rm_difference), intent(in) :: difference
      integer(c_int32_t), value :: mode
      integer(c_int32_t), value :: kind
      character(kind=c_char), intent(in) :: pattern(*)
      integer(c_size_t), value :: pattern_length
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      integer(c_int32_t), value :: calc
      integer(c_size_t), value :: decimals
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_render_with
    function c_interval_interval_parse(text, text_length, mode_word, mode_word_length, &
      no_normalize, kind, day_seconds, week_days, out, out_mode, out_kind, &
      detail) bind(C, name='rm_datelogic_interval_interval_parse') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      character(kind=c_char), intent(in) :: mode_word(*)
      integer(c_size_t), value :: mode_word_length
      integer(c_int32_t), value :: no_normalize
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(rm_difference), intent(out) :: out
      integer(c_int32_t), intent(out) :: out_mode
      integer(c_int32_t), intent(out) :: out_kind
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_parse
    function c_interval_interval_parse_words(text, text_length, mode_word, mode_word_length, &
      no_normalize, kind, day_seconds, week_days, settings, out, out_mode, out_kind, &
      detail) bind(C, name='rm_datelogic_interval_interval_parse_words') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      character(kind=c_char), intent(in) :: mode_word(*)
      integer(c_size_t), value :: mode_word_length
      integer(c_int32_t), value :: no_normalize
      integer(c_int32_t), value :: kind
      integer(c_int64_t), value :: day_seconds
      integer(c_int64_t), value :: week_days
      type(c_ptr), value :: settings
      type(rm_difference), intent(out) :: out
      integer(c_int32_t), intent(out) :: out_mode
      integer(c_int32_t), intent(out) :: out_kind
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_interval_interval_parse_words
    function c_date_set_datevalue_from_civil(zone, zone_length, fields, prefer_dst, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_from_civil') result(w_rc)
      import
      character(kind=c_char), intent(in) :: zone(*)
      integer(c_size_t), value :: zone_length
      type(rm_datetime), intent(in) :: fields
      integer(c_int32_t), value :: prefer_dst
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_from_civil
    function c_date_set_datevalue_from_utc(zone, zone_length, utc, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_from_utc') result(w_rc)
      import
      character(kind=c_char), intent(in) :: zone(*)
      integer(c_size_t), value :: zone_length
      integer(c_int64_t), value :: utc
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_from_utc
    function c_date_set_datevalue_in_zone(handle, zone, zone_length, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_in_zone') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: zone(*)
      integer(c_size_t), value :: zone_length
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_in_zone
    function c_date_set_datevalue_with_field(handle, field, field_length, value, has_flag, flag, &
      out, detail) bind(C, name='rm_datelogic_date_set_datevalue_with_field') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: field(*)
      integer(c_size_t), value :: field_length
      integer(c_int64_t), value :: value
      integer(c_int32_t), value :: has_flag
      integer(c_int64_t), value :: flag
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_with_field
    function c_date_set_datevalue_with_field_text(handle, field, field_length, value, has_flag, &
      flag, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_with_field_text') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: field(*)
      integer(c_size_t), value :: field_length
      integer(c_int64_t), value :: value
      integer(c_int32_t), value :: has_flag
      integer(c_int64_t), value :: flag
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_with_field_text
    function c_date_set_datevalue_free(handle, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_free') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_free
    function c_date_set_datevalue_zone(handle, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_zone') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_zone
    function c_date_set_datevalue_compact(handle, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_compact') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_compact
    function c_date_set_datevalue_fields(handle, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_fields') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_fields
    function c_date_set_datevalue_utc_fields(handle, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_utc_fields') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_utc_fields
    function c_date_set_datevalue_epoch_seconds(handle, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_epoch_seconds') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_epoch_seconds
    function c_date_set_datevalue_fields_in(handle, zone, zone_length, out, &
      detail) bind(C, name='rm_datelogic_date_set_datevalue_fields_in') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: zone(*)
      integer(c_size_t), value :: zone_length
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_date_set_datevalue_fields_in
    function c_business_calendar_new(settings, now, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_new') result(w_rc)
      import
      type(c_ptr), value :: settings
      type(rm_datetime), intent(in) :: now
      type(c_ptr), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_new
    function c_business_calendar_free(handle, &
      detail) bind(C, name='rm_datelogic_business_calendar_free') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_free
    function c_business_calendar_hours(handle, start, end, &
      detail) bind(C, name='rm_datelogic_business_calendar_hours') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int64_t), intent(out) :: start
      integer(c_int64_t), intent(out) :: end
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_hours
    function c_business_calendar_len(handle, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_len') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_len
    function c_business_calendar_is_empty(handle, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_is_empty') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_is_empty
    function c_business_calendar_list(handle, year, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_business_calendar_list') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int64_t), value :: year
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_list
    function c_business_calendar_labels_on(handle, value, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_business_calendar_labels_on') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_labels_on
    function c_business_calendar_is_working_day(handle, value, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_is_working_day') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_is_working_day
    function c_business_calendar_is_working_moment(handle, value, check_time, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_is_working_moment') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), value :: check_time
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_is_working_moment
    function c_business_calendar_next(handle, value, offset, check_time, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_next') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), value :: offset
      integer(c_int32_t), value :: check_time
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_next
    function c_business_calendar_previous(handle, value, offset, check_time, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_previous') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), value :: offset
      integer(c_int32_t), value :: check_time
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_previous
    function c_business_calendar_nearest(handle, value, later, out, &
      detail) bind(C, name='rm_datelogic_business_calendar_nearest') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(rm_datetime), intent(in) :: value
      integer(c_int32_t), value :: later
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_business_calendar_nearest
    function c_error_error_from_code(code, code_length, out, &
      detail) bind(C, name='rm_datelogic_error_error_from_code') result(w_rc)
      import
      character(kind=c_char), intent(in) :: code(*)
      integer(c_size_t), value :: code_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_error_error_from_code
    function c_encoding_is_known(name, name_length, out, &
      detail) bind(C, name='rm_datelogic_encoding_is_known') result(w_rc)
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_encoding_is_known
    function c_encoding_decode(name, name_length, bytes, bytes_length, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_encoding_decode') result(w_rc)
      import
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      character(kind=c_char), intent(in) :: bytes(*)
      integer(c_size_t), value :: bytes_length
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_encoding_decode
    function c_encoding_auto_candidates(language, language_length, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_encoding_auto_candidates') result(w_rc)
      import
      character(kind=c_char), intent(in) :: language(*)
      integer(c_size_t), value :: language_length
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_encoding_auto_candidates
    function c_language_wordtable_month_of(language, language_length, word, word_length, out, &
      detail) bind(C, name='rm_datelogic_language_wordtable_month_of') result(w_rc)
      import
      character(kind=c_char), intent(in) :: language(*)
      integer(c_size_t), value :: language_length
      character(kind=c_char), intent(in) :: word(*)
      integer(c_size_t), value :: word_length
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_language_wordtable_month_of
    function c_language_wordtable_weekday_of(language, language_length, word, word_length, out, &
      detail) bind(C, name='rm_datelogic_language_wordtable_weekday_of') result(w_rc)
      import
      character(kind=c_char), intent(in) :: language(*)
      integer(c_size_t), value :: language_length
      character(kind=c_char), intent(in) :: word(*)
      integer(c_size_t), value :: word_length
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_language_wordtable_weekday_of
    function c_language_wordtable_ordinal(language, language_length, number, buffer, capacity, &
      needed, detail) bind(C, name='rm_datelogic_language_wordtable_ordinal') result(w_rc)
      import
      character(kind=c_char), intent(in) :: language(*)
      integer(c_size_t), value :: language_length
      integer(c_int64_t), value :: number
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_language_wordtable_ordinal
    function c_language_wordtable_to_english(language, language_length, text, text_length, &
      names, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_language_wordtable_to_english') result(w_rc)
      import
      character(kind=c_char), intent(in) :: language(*)
      integer(c_size_t), value :: language_length
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int32_t), value :: names
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_language_wordtable_to_english
    function c_navigation_weekday_from_text(language, language_length, text, text_length, out, &
      detail) bind(C, name='rm_datelogic_navigation_weekday_from_text') result(w_rc)
      import
      character(kind=c_char), intent(in) :: language(*)
      integer(c_size_t), value :: language_length
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_navigation_weekday_from_text
    function c_navigation_utc_seconds(zone, zone_length, local, out, &
      detail) bind(C, name='rm_datelogic_navigation_utc_seconds') result(w_rc)
      import
      character(kind=c_char), intent(in) :: zone(*)
      integer(c_size_t), value :: zone_length
      type(rm_datetime), intent(in) :: local
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_navigation_utc_seconds
    function c_supplied_date_text_flags(text, text_length, out, &
      detail) bind(C, name='rm_datelogic_supplied_date_text_flags') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_supplied_date_text_flags
    function c_supplied_time_text_flags(text, text_length, out, &
      detail) bind(C, name='rm_datelogic_supplied_time_text_flags') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_supplied_time_text_flags
    function c_parse_short_year(two_digits, rule_kind, rule_n, current_year, out, &
      detail) bind(C, name='rm_datelogic_parse_short_year') result(w_rc)
      import
      integer(c_int64_t), value :: two_digits
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      integer(c_int64_t), value :: current_year
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_parse_short_year
    function c_parse_parse_iso_date(text, text_length, today, rule_kind, rule_n, out, &
      detail) bind(C, name='rm_datelogic_parse_parse_iso_date') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_datetime), intent(in) :: today
      integer(c_int32_t), value :: rule_kind
      integer(c_int32_t), value :: rule_n
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_parse_parse_iso_date
    function c_parse_text_read_time_text(text, text_length, out, &
      detail) bind(C, name='rm_datelogic_parse_text_read_time_text') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_parse_text_read_time_text
    function c_pattern_parse_with_pattern(handle, pattern, pattern_length, text, text_length, &
      out_utc, out_offset, &
      detail) bind(C, name='rm_datelogic_pattern_parse_with_pattern') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: pattern(*)
      integer(c_size_t), value :: pattern_length
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int64_t), intent(out) :: out_utc
      integer(c_int64_t), intent(out) :: out_offset
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_pattern_parse_with_pattern
    function c_recurrence_recurrence_frequency_text(handle, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_frequency_text') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_frequency_text
    function c_recurrence_recurrence_describe(handle, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_describe') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_describe
    function c_recurrence_recurrence_modifier_text(handle, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_modifier_text') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_modifier_text
    function c_recurrence_recurrence_nth(handle, settings, now, n, out, found, &
      detail) bind(C, name='rm_datelogic_recurrence_recurrence_nth') result(w_rc)
      import
      type(c_ptr), value :: handle
      type(c_ptr), value :: settings
      type(rm_datetime), intent(in) :: now
      integer(c_int64_t), value :: n
      type(rm_datetime), intent(out) :: out
      integer(c_int32_t), intent(out) :: found
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_recurrence_nth
    function c_recurrence_frequency_parse(text, text_length, &
      detail) bind(C, name='rm_datelogic_recurrence_frequency_parse') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_frequency_parse
    function c_recurrence_frequency_text(text, text_length, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_recurrence_frequency_text') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_frequency_text
    function c_recurrence_frequency_is_fixed_date(text, text_length, out, &
      detail) bind(C, name='rm_datelogic_recurrence_frequency_is_fixed_date') result(w_rc)
      import
      character(kind=c_char), intent(in) :: text(*)
      integer(c_size_t), value :: text_length
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_frequency_is_fixed_date
    function c_recurrence_shown(value, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_recurrence_shown') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_recurrence_shown
    function c_settings_context_get(handle, name, name_length, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_settings_context_get') result(w_rc)
      import
      type(c_ptr), value :: handle
      character(kind=c_char), intent(in) :: name(*)
      integer(c_size_t), value :: name_length
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_get
    function c_settings_context_first_weekday(handle, out, &
      detail) bind(C, name='rm_datelogic_settings_context_first_weekday') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_first_weekday
    function c_settings_context_us_order(handle, out, &
      detail) bind(C, name='rm_datelogic_settings_context_us_order') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_us_order
    function c_settings_context_all_hours(handle, out, &
      detail) bind(C, name='rm_datelogic_settings_context_all_hours') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_all_hours
    function c_settings_context_nearest_prefers_later(handle, out, &
      detail) bind(C, name='rm_datelogic_settings_context_nearest_prefers_later') result(w_rc)
      import
      type(c_ptr), value :: handle
      integer(c_int32_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_settings_context_nearest_prefers_later
    function c_zone_events_seconds_of(value, out, &
      detail) bind(C, name='rm_datelogic_zone_events_seconds_of') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      integer(c_int64_t), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_zone_events_seconds_of
    function c_zone_events_fields_from(seconds, out, &
      detail) bind(C, name='rm_datelogic_zone_events_fields_from') result(w_rc)
      import
      integer(c_int64_t), value :: seconds
      type(rm_datetime), intent(out) :: out
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_zone_events_fields_from
    function c_text_session_shown(value, buffer, capacity, needed, &
      detail) bind(C, name='rm_datelogic_text_session_shown') result(w_rc)
      import
      type(rm_datetime), intent(in) :: value
      character(kind=c_char), intent(out) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_size_t), intent(out) :: needed
      type(rm_detail), intent(out) :: detail
      integer(c_int32_t) :: w_rc
    end function c_text_session_shown
  end interface

  public :: calendar_is_leap_year
  public :: calendar_days_in_year
  public :: calendar_days_in_month
  public :: calendar_day_number
  public :: calendar_date_of_day_number
  public :: calendar_days_in_all_months
  public :: calendar_expand_short_year
  public :: calendar_date_of_ordinal
  public :: calendar_nth_weekday
  public :: calendar_weekday
  public :: calendar_epoch_seconds
  public :: calendar_civil_from_epoch
  public :: calendar_is_valid_date_time
  public :: calendar_is_valid_clock
  public :: calendar_day_of_year
  public :: compare_compare_fields
  public :: week_weeks_in_year
  public :: week_week_pair
  public :: week_week_start
  public :: arithmetic_add_fields
  public :: instant_parse_shown_utc
  public :: instant_format_shown_utc
  public :: settings_context_new
  public :: settings_context_free
  public :: settings_set_language
  public :: settings_set_date_order
  public :: settings_context_add_holiday
  public :: settings_set_working_day
  public :: parse_parse_date_text
  public :: format_render
  public :: working_step
  public :: recurrence_recurrence_new
  public :: recurrence_recurrence_free
  public :: recurrence_recurrence_set_frequency
  public :: recurrence_set_anchor
  public :: recurrence_set_lower
  public :: recurrence_set_upper
  public :: recurrence_recurrence_dates
  public :: working_is_working_time
  public :: working_nearest
  public :: business_arith_add_business_in
  public :: business_arith_invert_business_in
  public :: edge_calendar_civil_fields
  public :: edge_calendar_weekday_name
  public :: edge_calendar_weekday_number
  public :: edge_calendar_shown
  public :: edge_calendar_ordinal_date
  public :: edge_calendar_numbered_day
  public :: edge_calendar_numbered_weekday
  public :: edge_calendar_week_text
  public :: edge_calendar_week_start_fields
  public :: week_weekonerule_parse
  public :: week_weekrules_week_year_start_number
  public :: week_weekrules_week_year_start
  public :: week_weekrules_week_in_calendar_year
  public :: arithmetic_add_interval
  public :: arithmetic_invert_interval
  public :: arithmetic_add_business
  public :: arithmetic_invert_business
  public :: arithmetic_calcmode_from_name
  public :: arithmetic_difference
  public :: arithmetic_check_size
  public :: arithmetic_range_interrupts
  public :: arithmetic_civil
  public :: compare_compare_durations
  public :: compare_compare_texts
  public :: interval_calc_from_name
  public :: interval_mode_name
  public :: interval_kind_name
  public :: interval_kind_from_name
  public :: interval_interval_field_text
  public :: interval_interval_text
  public :: interval_interval_text_carry
  public :: interval_interval_normalized
  public :: interval_interval_length_seconds
  public :: interval_interval_convert
  public :: interval_interval_combine
  public :: interval_interval_compare
  public :: interval_interval_render
  public :: interval_interval_render_with
  public :: interval_interval_parse
  public :: interval_interval_parse_words
  public :: date_set_datevalue_from_civil
  public :: date_set_datevalue_from_utc
  public :: date_set_datevalue_in_zone
  public :: date_set_datevalue_with_field
  public :: date_set_datevalue_with_field_text
  public :: date_set_datevalue_free
  public :: date_set_datevalue_zone
  public :: date_set_datevalue_compact
  public :: date_set_datevalue_fields
  public :: date_set_datevalue_utc_fields
  public :: date_set_datevalue_epoch_seconds
  public :: date_set_datevalue_fields_in
  public :: business_calendar_new
  public :: business_calendar_free
  public :: business_calendar_hours
  public :: business_calendar_len
  public :: business_calendar_is_empty
  public :: business_calendar_list
  public :: business_calendar_labels_on
  public :: business_calendar_is_working_day
  public :: business_calendar_is_working_moment
  public :: business_calendar_next
  public :: business_calendar_previous
  public :: business_calendar_nearest
  public :: error_error_from_code
  public :: encoding_is_known
  public :: encoding_decode
  public :: encoding_auto_candidates
  public :: language_wordtable_month_of
  public :: language_wordtable_weekday_of
  public :: language_wordtable_ordinal
  public :: language_wordtable_to_english
  public :: navigation_weekday_from_text
  public :: navigation_utc_seconds
  public :: supplied_date_text_flags
  public :: supplied_time_text_flags
  public :: parse_short_year
  public :: parse_parse_iso_date
  public :: parse_text_read_time_text
  public :: pattern_parse_with_pattern
  public :: recurrence_recurrence_frequency_text
  public :: recurrence_recurrence_describe
  public :: recurrence_recurrence_modifier_text
  public :: recurrence_recurrence_nth
  public :: recurrence_frequency_parse
  public :: recurrence_frequency_text
  public :: recurrence_frequency_is_fixed_date
  public :: recurrence_shown
  public :: settings_context_get
  public :: settings_context_first_weekday
  public :: settings_context_us_order
  public :: settings_context_all_hours
  public :: settings_context_nearest_prefers_later
  public :: zone_events_seconds_of
  public :: zone_events_fields_from
  public :: text_session_shown

contains

  ! The text of a failed call: status name, argument name and error code of the library.
  subroutine w_report(code, detail, names, stat, errmsg)
    integer(c_int32_t), intent(in) :: code
    type(rm_detail), intent(in) :: detail
    character(len=*), intent(in) :: names(:)
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    character(len=24) :: argument
    character(len=40) :: reason
    character(len=200) :: message
    if (code == 0_c_int32_t) then
      if (present(stat)) stat = 0
      return
    end if
    argument = 'none'
    if (detail%argument >= 0 .and. detail%argument < size(names)) argument = names(detail%argument + 1)
    reason = ''
    if (code == 4_c_int32_t) then
      if (detail%reason == -1_c_int32_t) then
        reason = 'pattern-invalid-regex'
      else if (detail%reason == -2_c_int32_t) then
        reason = 'pattern-no-match'
      else if (detail%reason >= 0 .and. detail%reason < size(reasons)) then
        reason = reasons(detail%reason + 1)
      end if
    end if
    write (message, '(a, ": argument ", a, ": ", a)') trim(status_name(code)), trim(argument), trim(reason)
    if (present(stat)) then
      stat = int(code)
      if (present(errmsg)) errmsg = message
    else
      error stop trim(message)
    end if
  end subroutine w_report

  function status_name(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=16) :: name
    select case (code)
    case (1_c_int32_t)
      name = 'null-pointer'
    case (2_c_int32_t)
      name = 'invalid-utf8'
    case (3_c_int32_t)
      name = 'buffer-too-small'
    case (4_c_int32_t)
      name = 'error'
    case default
      name = 'panic'
    end select
  end function status_name

  ! Text from a C buffer of a known length.
  subroutine w_text(buffer, needed, text)
    character(kind=c_char), intent(in) :: buffer(:)
    integer(c_size_t), intent(in) :: needed
    character(len=:), allocatable, intent(out) :: text
    integer :: i
    allocate (character(len=int(needed)) :: text)
    do i = 1, int(needed)
      text(i:i) = buffer(i)
    end do
  end subroutine w_text

  ! The clock of the system, as UTC fields. The library gives the arithmetic.
  subroutine w_clock(now)
    type(rm_datetime), intent(out) :: now
    integer :: v(8)
    integer(c_int64_t) :: seconds
    type(rm_datetime) :: local
    type(rm_detail) :: detail
    integer(c_int32_t) :: code
    call date_and_time(values=v)
    local = rm_datetime(int(v(1), c_int64_t), int(v(2), c_int32_t), int(v(3), c_int32_t), int(v(5), c_int32_t), &
                        int(v(6), c_int32_t), int(v(7), c_int32_t), 0_c_int32_t, 0_c_int32_t)
    code = c_calendar_epoch_seconds(local, seconds, detail)
    seconds = seconds - int(v(4), c_int64_t) * 60_c_int64_t
    code = c_calendar_civil_from_epoch(seconds, now, detail)
    if (code /= 0_c_int32_t) error stop 'ricemath_datelogic: the system clock is not usable'
  end subroutine w_clock

  subroutine calendar_is_leap_year(year, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_calendar_is_leap_year(year, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine calendar_is_leap_year

  subroutine calendar_days_in_year(year, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'result']
        w_code = c_calendar_days_in_year(year, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_days_in_year

  subroutine calendar_days_in_month(year, month, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'month', &
      'result']
        w_code = c_calendar_days_in_month(year, month, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_days_in_month

  subroutine calendar_day_number(year, month, day, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(in) :: day
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'month', 'day', &
      'result']
        w_code = c_calendar_day_number(year, month, day, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_day_number

  subroutine calendar_date_of_day_number(number, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: number
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'number', 'result']
        w_code = c_calendar_date_of_day_number(number, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_date_of_day_number

  subroutine calendar_days_in_all_months(year, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int32_t), intent(out) :: result(12)
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'result']
        w_code = c_calendar_days_in_all_months(year, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_days_in_all_months

  subroutine calendar_expand_short_year(two_digits, current_year, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: two_digits
    integer(c_int64_t), intent(in) :: current_year
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'two_digits', &
      'current_year', 'result']
        w_code = c_calendar_expand_short_year(two_digits, current_year, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_expand_short_year

  subroutine calendar_date_of_ordinal(year, ordinal, out_month, out_day, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: ordinal
    integer(c_int64_t), intent(out) :: out_month
    integer(c_int64_t), intent(out) :: out_day
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'ordinal', &
      'out_month', 'out_day']
        w_code = c_calendar_date_of_ordinal(year, ordinal, out_month, out_day, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_date_of_ordinal

  subroutine calendar_nth_weekday(year, n, weekday_number, month, out_found, result, stat, &
    errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: n
    integer(c_int64_t), intent(in) :: weekday_number
    integer(c_int64_t), intent(in) :: month
    logical, intent(out) :: out_found
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'n', &
      'weekday_number', 'month', 'out_found', 'result']
    integer(c_int32_t) :: w_out_found
        w_code = c_calendar_nth_weekday(year, n, weekday_number, month, w_out_found, result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    out_found = w_out_found /= 0
  end subroutine calendar_nth_weekday

  subroutine calendar_weekday(year, month, day, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(in) :: day
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'month', 'day', &
      'result']
        w_code = c_calendar_weekday(year, month, day, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_weekday

  subroutine calendar_epoch_seconds(value, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'result']
        w_code = c_calendar_epoch_seconds(value, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_epoch_seconds

  subroutine calendar_civil_from_epoch(seconds, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: seconds
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'seconds', 'result']
        w_code = c_calendar_civil_from_epoch(seconds, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_civil_from_epoch

  subroutine calendar_is_valid_date_time(value, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_calendar_is_valid_date_time(value, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine calendar_is_valid_date_time

  subroutine calendar_is_valid_clock(hour, minute, second, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: hour
    integer(c_int64_t), intent(in) :: minute
    integer(c_int64_t), intent(in) :: second
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'hour', 'minute', &
      'second', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_calendar_is_valid_clock(hour, minute, second, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine calendar_is_valid_clock

  subroutine calendar_day_of_year(year, month, day, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(in) :: day
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'month', 'day', &
      'result']
        w_code = c_calendar_day_of_year(year, month, day, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine calendar_day_of_year

  subroutine compare_compare_fields(left, right, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: left(:)
    integer(c_int64_t), intent(in) :: right(:)
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'left', 'left', 'right', &
      'right', 'result']
        w_code = c_compare_compare_fields([left, 0_c_int64_t], int(size(left), c_size_t), &
          [right, 0_c_int64_t], int(size(right), c_size_t), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine compare_compare_fields

  subroutine week_weeks_in_year(first_weekday, rule_kind, rule_n, year, result, stat, errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'year', 'result']
        w_code = c_week_weeks_in_year(first_weekday, rule_kind, rule_n, year, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_weeks_in_year

  subroutine week_week_pair(first_weekday, rule_kind, rule_n, year, month, day, out_week_year, &
    out_week, stat, errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(in) :: day
    integer(c_int64_t), intent(out) :: out_week_year
    integer(c_int64_t), intent(out) :: out_week
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'year', 'month', 'day', 'out_week_year', 'out_week']
        w_code = c_week_week_pair(first_weekday, rule_kind, rule_n, year, month, day, &
          out_week_year, out_week, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_week_pair

  subroutine week_week_start(first_weekday, rule_kind, rule_n, week_year, week, result, stat, &
    errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: week_year
    integer(c_int64_t), intent(in) :: week
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'week_year', 'week', 'result']
        w_code = c_week_week_start(first_weekday, rule_kind, rule_n, week_year, week, result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_week_start

  subroutine arithmetic_add_fields(value, difference, subtract, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    logical, intent(in) :: subtract
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'difference', &
      'subtract', 'result']
        w_code = c_arithmetic_add_fields(value, difference, &
          merge(1_c_int32_t, 0_c_int32_t, subtract), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_add_fields

  subroutine instant_parse_shown_utc(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result']
        w_code = c_instant_parse_shown_utc(text // c_null_char, int(len(text), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine instant_parse_shown_utc

  subroutine instant_format_shown_utc(value, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_instant_format_shown_utc(value, w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine instant_format_shown_utc

  subroutine settings_context_new(result, stat, errmsg)
    type(rm_settings), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'result']
    type(c_ptr) :: w_ptr
        w_code = c_settings_context_new(w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine settings_context_new

  subroutine settings_context_free(handle, stat, errmsg)
    type(rm_settings), intent(inout) :: handle
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle']
    w_code = c_settings_context_free(handle%ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code == 0_c_int32_t) handle%ptr = c_null_ptr
  end subroutine settings_context_free

  subroutine settings_set_language(handle, text, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'text', 'text']
        w_code = c_settings_set_language(handle%ptr, text // c_null_char, &
          int(len(text), c_size_t), w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine settings_set_language

  subroutine settings_set_date_order(handle, us_order, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    logical, intent(in) :: us_order
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'us_order']
        w_code = c_settings_set_date_order(handle%ptr, merge(1_c_int32_t, 0_c_int32_t, us_order), &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine settings_set_date_order

  subroutine settings_context_add_holiday(handle, date, name, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    character(len=*), intent(in) :: date
    character(len=*), intent(in) :: name
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'date', 'date', &
      'name', 'name']
        w_code = c_settings_context_add_holiday(handle%ptr, date // c_null_char, &
          int(len(date), c_size_t), name // c_null_char, int(len(name), c_size_t), w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine settings_context_add_holiday

  subroutine settings_set_working_day(handle, start_seconds, end_seconds, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    integer(c_int32_t), intent(in) :: start_seconds
    integer(c_int32_t), intent(in) :: end_seconds
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', &
      'start_seconds', 'end_seconds']
        w_code = c_settings_set_working_day(handle%ptr, start_seconds, end_seconds, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine settings_set_working_day

  subroutine parse_parse_date_text(handle, text, result, today, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    character(len=*), intent(in) :: text
    type(rm_datetime), intent(out) :: result
    type(rm_datetime), intent(in), optional :: today
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'text', 'text', &
      'today', 'result']
    type(rm_datetime) :: w_today
    if (present(today)) then
      w_today = today
    else
      call w_clock(w_today)
    end if
        w_code = c_parse_parse_date_text(handle%ptr, text // c_null_char, &
          int(len(text), c_size_t), w_today, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine parse_parse_date_text

  subroutine format_render(handle, value, pattern, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    character(len=*), intent(in) :: pattern
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'pattern', 'pattern', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_format_render(handle%ptr, value, pattern // c_null_char, &
        int(len(pattern), c_size_t), w_buf, int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine format_render

  subroutine working_step(handle, value, days, backward, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    integer(c_int64_t), intent(in) :: days
    logical, intent(in) :: backward
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'days', 'backward', 'result']
        w_code = c_working_step(handle%ptr, value, days, &
          merge(1_c_int32_t, 0_c_int32_t, backward), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine working_step

  subroutine recurrence_recurrence_new(result, stat, errmsg)
    type(rm_recurrence), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'result']
    type(c_ptr) :: w_ptr
        w_code = c_recurrence_recurrence_new(w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine recurrence_recurrence_new

  subroutine recurrence_recurrence_free(handle, stat, errmsg)
    type(rm_recurrence), intent(inout) :: handle
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle']
    w_code = c_recurrence_recurrence_free(handle%ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code == 0_c_int32_t) handle%ptr = c_null_ptr
  end subroutine recurrence_recurrence_free

  subroutine recurrence_recurrence_set_frequency(handle, settings, text, now, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    type(rm_settings), intent(in) :: settings
    character(len=*), intent(in) :: text
    type(rm_datetime), intent(in), optional :: now
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'settings', &
      'now', 'text', 'text']
    type(rm_datetime) :: w_now
    if (present(now)) then
      w_now = now
    else
      call w_clock(w_now)
    end if
        w_code = c_recurrence_recurrence_set_frequency(handle%ptr, settings%ptr, w_now, &
          text // c_null_char, int(len(text), c_size_t), w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine recurrence_recurrence_set_frequency

  subroutine recurrence_set_anchor(handle, value, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value']
        w_code = c_recurrence_set_anchor(handle%ptr, value, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine recurrence_set_anchor

  subroutine recurrence_set_lower(handle, value, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value']
        w_code = c_recurrence_set_lower(handle%ptr, value, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine recurrence_set_lower

  subroutine recurrence_set_upper(handle, value, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value']
        w_code = c_recurrence_set_upper(handle%ptr, value, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine recurrence_set_upper

  subroutine recurrence_recurrence_dates(handle, settings, low, high, dates, now, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    type(rm_settings), intent(in) :: settings
    type(rm_datetime), intent(in) :: low
    type(rm_datetime), intent(in) :: high
    type(rm_datetime), allocatable, intent(out) :: dates(:)
    type(rm_datetime), intent(in), optional :: now
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'settings', &
      'now', 'low', 'high', 'dates', 'dates', 'dates']
    type(rm_datetime) :: w_now
    type(rm_datetime), allocatable :: w_dates(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    if (present(now)) then
      w_now = now
    else
      call w_clock(w_now)
    end if
    w_cap = 256_c_size_t
    do
      allocate(w_dates(w_cap))
      w_code = c_recurrence_recurrence_dates(handle%ptr, settings%ptr, w_now, low, high, &
        w_dates, int(size(w_dates), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_dates)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    allocate(dates(w_needed))
    dates = w_dates(1:w_needed)
  end subroutine recurrence_recurrence_dates

  subroutine working_is_working_time(handle, value, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'result']
    integer(c_int32_t) :: w_result
        w_code = c_working_is_working_time(handle%ptr, value, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine working_is_working_time

  subroutine working_nearest(handle, value, later, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    logical, intent(in) :: later
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'later', 'result']
        w_code = c_working_nearest(handle%ptr, value, merge(1_c_int32_t, 0_c_int32_t, later), &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine working_nearest

  subroutine business_arith_add_business_in(handle, value, difference, kind_code, subtract, &
    day_start, day_seconds, week_days, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    logical, intent(in) :: subtract
    integer(c_int64_t), intent(in) :: day_start
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'difference', 'kind_code', 'subtract', 'day_start', 'day_seconds', 'week_days', 'result']
        w_code = c_business_arith_add_business_in(handle%ptr, value, difference, kind_code, &
          merge(1_c_int32_t, 0_c_int32_t, subtract), day_start, day_seconds, week_days, result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_arith_add_business_in

  subroutine business_arith_invert_business_in(handle, value, difference, kind_code, day_start, &
    day_seconds, week_days, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_start
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'difference', 'kind_code', 'day_start', 'day_seconds', 'week_days', 'result']
        w_code = c_business_arith_invert_business_in(handle%ptr, value, difference, kind_code, &
          day_start, day_seconds, week_days, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_arith_invert_business_in

  subroutine edge_calendar_civil_fields(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result']
        w_code = c_edge_calendar_civil_fields(text // c_null_char, int(len(text), c_size_t), &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine edge_calendar_civil_fields

  subroutine edge_calendar_weekday_name(number, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: number
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'number', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_edge_calendar_weekday_name(number, w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine edge_calendar_weekday_name

  subroutine edge_calendar_weekday_number(name, result, stat, errmsg)
    character(len=*), intent(in) :: name
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'name', 'name', 'result']
        w_code = c_edge_calendar_weekday_number(name // c_null_char, int(len(name), c_size_t), &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine edge_calendar_weekday_number

  subroutine edge_calendar_shown(value, with_clock, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    logical, intent(in) :: with_clock
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'with_clock', &
      'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_edge_calendar_shown(value, merge(1_c_int32_t, 0_c_int32_t, with_clock), w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine edge_calendar_shown

  subroutine edge_calendar_ordinal_date(year, day, result, found, has_fraction, stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    real(c_double), intent(in) :: day
    type(rm_datetime), intent(out) :: result
    logical, intent(out) :: found
    logical, intent(out) :: has_fraction
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'day', 'result', &
      'found', 'has_fraction']
    integer(c_int32_t) :: w_found
    integer(c_int32_t) :: w_has_fraction
        w_code = c_edge_calendar_ordinal_date(year, day, result, w_found, w_has_fraction, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    found = w_found /= 0
    has_fraction = w_has_fraction /= 0
  end subroutine edge_calendar_ordinal_date

  subroutine edge_calendar_numbered_day(number, result, found, stat, errmsg)
    integer(c_int64_t), intent(in) :: number
    type(rm_datetime), intent(out) :: result
    logical, intent(out) :: found
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'number', 'result', &
      'found']
    integer(c_int32_t) :: w_found
        w_code = c_edge_calendar_numbered_day(number, result, w_found, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    found = w_found /= 0
  end subroutine edge_calendar_numbered_day

  subroutine edge_calendar_numbered_weekday(year, month, weekday, occurrence, result, found, &
    stat, errmsg)
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(in) :: weekday
    integer(c_int64_t), intent(in) :: occurrence
    type(rm_datetime), intent(out) :: result
    logical, intent(out) :: found
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'year', 'month', &
      'weekday', 'occurrence', 'result', 'found']
    integer(c_int32_t) :: w_found
        w_code = c_edge_calendar_numbered_weekday(year, month, weekday, occurrence, result, &
          w_found, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    found = w_found /= 0
  end subroutine edge_calendar_numbered_weekday

  subroutine edge_calendar_week_text(first_weekday, rule_kind, rule_n, value, result, stat, &
    errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    type(rm_datetime), intent(in) :: value
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'value', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_edge_calendar_week_text(first_weekday, rule_kind, rule_n, value, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine edge_calendar_week_text

  subroutine edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week, &
    result, stat, errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: week
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'year', 'week', 'result']
        w_code = c_edge_calendar_week_start_fields(first_weekday, rule_kind, rule_n, year, week, &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine edge_calendar_week_start_fields

  subroutine week_weekonerule_parse(text, out_kind, out_n, stat, errmsg)
    character(len=*), intent(in) :: text
    integer(c_int32_t), intent(out) :: out_kind
    integer(c_int32_t), intent(out) :: out_n
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', &
      'out_kind', 'out_n']
        w_code = c_week_weekonerule_parse(text // c_null_char, int(len(text), c_size_t), out_kind, &
          out_n, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_weekonerule_parse

  subroutine week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year, &
    result, stat, errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'year', 'result']
        w_code = c_week_weekrules_week_year_start_number(first_weekday, rule_kind, rule_n, year, &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_weekrules_week_year_start_number

  subroutine week_weekrules_week_year_start(first_weekday, rule_kind, rule_n, year, result, &
    stat, errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: year
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'year', 'result']
        w_code = c_week_weekrules_week_year_start(first_weekday, rule_kind, rule_n, year, result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_weekrules_week_year_start

  subroutine week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, month, &
    day, result, stat, errmsg)
    integer(c_int32_t), intent(in) :: first_weekday
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: year
    integer(c_int64_t), intent(in) :: month
    integer(c_int64_t), intent(in) :: day
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'first_weekday', &
      'rule_kind', 'rule_n', 'year', 'month', 'day', 'result']
        w_code = c_week_weekrules_week_in_calendar_year(first_weekday, rule_kind, rule_n, year, &
          month, day, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine week_weekrules_week_in_calendar_year

  subroutine arithmetic_add_interval(value, difference, kind_code, subtract, result, stat, &
    errmsg)
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    logical, intent(in) :: subtract
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'difference', &
      'kind_code', 'subtract', 'result']
        w_code = c_arithmetic_add_interval(value, difference, kind_code, &
          merge(1_c_int32_t, 0_c_int32_t, subtract), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_add_interval

  subroutine arithmetic_invert_interval(value, difference, kind_code, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'difference', &
      'kind_code', 'result']
        w_code = c_arithmetic_invert_interval(value, difference, kind_code, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_invert_interval

  subroutine arithmetic_add_business(value, difference, kind_code, subtract, day_start, &
    day_seconds, week_days, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    logical, intent(in) :: subtract
    integer(c_int64_t), intent(in) :: day_start
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'difference', &
      'kind_code', 'subtract', 'day_start', 'day_seconds', 'week_days', 'result']
        w_code = c_arithmetic_add_business(value, difference, kind_code, &
          merge(1_c_int32_t, 0_c_int32_t, subtract), day_start, day_seconds, week_days, result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_add_business

  subroutine arithmetic_invert_business(value, difference, kind_code, day_start, day_seconds, &
    week_days, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_start
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'difference', &
      'kind_code', 'day_start', 'day_seconds', 'week_days', 'result']
        w_code = c_arithmetic_invert_business(value, difference, kind_code, day_start, &
          day_seconds, week_days, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_invert_business

  subroutine arithmetic_calcmode_from_name(name, result, stat, errmsg)
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'name', 'name', 'result']
        w_code = c_arithmetic_calcmode_from_name(name // c_null_char, int(len(name), c_size_t), &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_calcmode_from_name

  subroutine arithmetic_difference(from_value, to_value, calc_mode, day_start, day_seconds, &
    week_days, result, out_mode, stat, errmsg)
    type(rm_datetime), intent(in) :: from_value
    type(rm_datetime), intent(in) :: to_value
    integer(c_int32_t), intent(in) :: calc_mode
    integer(c_int64_t), intent(in) :: day_start
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_difference), intent(out) :: result
    integer(c_int32_t), intent(out) :: out_mode
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'from_value', 'to_value', &
      'calc_mode', 'day_start', 'day_seconds', 'week_days', 'result', 'out_mode']
        w_code = c_arithmetic_difference(from_value, to_value, calc_mode, day_start, day_seconds, &
          week_days, result, out_mode, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_difference

  subroutine arithmetic_check_size(difference, kind_code, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', &
      'kind_code']
        w_code = c_arithmetic_check_size(difference, kind_code, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine arithmetic_check_size

  subroutine arithmetic_range_interrupts(difference, kind_code, subtract, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: kind_code
    logical, intent(in) :: subtract
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', &
      'kind_code', 'subtract', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_arithmetic_range_interrupts(difference, kind_code, &
          merge(1_c_int32_t, 0_c_int32_t, subtract), w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine arithmetic_range_interrupts

  subroutine arithmetic_civil(function_name, left, right, subtract, result, stat, errmsg)
    character(len=*), intent(in) :: function_name
    character(len=*), intent(in) :: left
    character(len=*), intent(in) :: right
    logical, intent(in) :: subtract
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'function_name', &
      'function_name', 'left', 'left', 'right', 'right', 'subtract', 'result', 'result', &
      'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_arithmetic_civil(function_name // c_null_char, &
        int(len(function_name), c_size_t), left // c_null_char, int(len(left), c_size_t), &
        right // c_null_char, int(len(right), c_size_t), &
        merge(1_c_int32_t, 0_c_int32_t, subtract), w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine arithmetic_civil

  subroutine compare_compare_durations(left, right, mode, kind_code, day_seconds, week_days, &
    result, stat, errmsg)
    type(rm_difference), intent(in) :: left
    type(rm_difference), intent(in) :: right
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'left', 'right', 'mode', &
      'kind_code', 'day_seconds', 'week_days', 'result']
        w_code = c_compare_compare_durations(left, right, mode, kind_code, day_seconds, week_days, &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine compare_compare_durations

  subroutine compare_compare_texts(left, right, settings, result, stat, errmsg)
    character(len=*), intent(in) :: left
    character(len=*), intent(in) :: right
    type(rm_settings), intent(in) :: settings
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'left', 'left', 'right', &
      'right', 'settings', 'result']
        w_code = c_compare_compare_texts(left // c_null_char, int(len(left), c_size_t), &
          right // c_null_char, int(len(right), c_size_t), settings%ptr, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine compare_compare_texts

  subroutine interval_calc_from_name(name, result, stat, errmsg)
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'name', 'name', 'result']
        w_code = c_interval_calc_from_name(name // c_null_char, int(len(name), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_calc_from_name

  subroutine interval_mode_name(mode, result, stat, errmsg)
    integer(c_int32_t), intent(in) :: mode
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'mode', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_mode_name(mode, w_buf, int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_mode_name

  subroutine interval_kind_name(kind_code, result, stat, errmsg)
    integer(c_int32_t), intent(in) :: kind_code
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'kind_code', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_kind_name(kind_code, w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_kind_name

  subroutine interval_kind_from_name(name, result, stat, errmsg)
    character(len=*), intent(in) :: name
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'name', 'name', 'result']
        w_code = c_interval_kind_from_name(name // c_null_char, int(len(name), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_kind_from_name

  subroutine interval_interval_field_text(difference, mode, kind_code, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_interval_field_text(difference, mode, kind_code, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_interval_field_text

  subroutine interval_interval_text(difference, mode, kind_code, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_interval_text(difference, mode, kind_code, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_interval_text

  subroutine interval_interval_text_carry(difference, mode, kind_code, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_interval_text_carry(difference, mode, kind_code, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_interval_text_carry

  subroutine interval_interval_normalized(difference, mode, kind_code, day_seconds, week_days, &
    result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_difference), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'day_seconds', 'week_days', 'result']
        w_code = c_interval_interval_normalized(difference, mode, kind_code, day_seconds, &
          week_days, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_normalized

  subroutine interval_interval_length_seconds(difference, mode, kind_code, day_seconds, &
    week_days, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'day_seconds', 'week_days', 'result']
        w_code = c_interval_interval_length_seconds(difference, mode, kind_code, day_seconds, &
          week_days, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_length_seconds

  subroutine interval_interval_convert(difference, mode, kind_code, to_kind, day_seconds, &
    week_days, result, out_kind, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int32_t), intent(in) :: to_kind
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_difference), intent(out) :: result
    integer(c_int32_t), intent(out) :: out_kind
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'to_kind', 'day_seconds', 'week_days', 'result', 'out_kind']
        w_code = c_interval_interval_convert(difference, mode, kind_code, to_kind, day_seconds, &
          week_days, result, out_kind, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_convert

  subroutine interval_interval_combine(left, right, mode, kind_code, subtract, normalize, &
    day_seconds, week_days, result, stat, errmsg)
    type(rm_difference), intent(in) :: left
    type(rm_difference), intent(in) :: right
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    logical, intent(in) :: subtract
    logical, intent(in) :: normalize
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_difference), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'left', 'right', 'mode', &
      'kind_code', 'subtract', 'normalize', 'day_seconds', 'week_days', 'result']
        w_code = c_interval_interval_combine(left, right, mode, kind_code, &
          merge(1_c_int32_t, 0_c_int32_t, subtract), merge(1_c_int32_t, 0_c_int32_t, normalize), &
          day_seconds, week_days, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_combine

  subroutine interval_interval_compare(left, right, mode, kind_code, day_seconds, week_days, &
    result, stat, errmsg)
    type(rm_difference), intent(in) :: left
    type(rm_difference), intent(in) :: right
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'left', 'right', 'mode', &
      'kind_code', 'day_seconds', 'week_days', 'result']
        w_code = c_interval_interval_compare(left, right, mode, kind_code, day_seconds, week_days, &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_compare

  subroutine interval_interval_render(difference, mode, kind_code, pattern, day_seconds, &
    week_days, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    character(len=*), intent(in) :: pattern
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'pattern', 'pattern', 'day_seconds', 'week_days', 'result', 'result', &
      'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_interval_render(difference, mode, kind_code, pattern // c_null_char, &
        int(len(pattern), c_size_t), day_seconds, week_days, w_buf, int(size(w_buf), c_size_t), &
        w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_interval_render

  subroutine interval_interval_render_with(difference, mode, kind_code, pattern, day_seconds, &
    week_days, calc, decimals, result, stat, errmsg)
    type(rm_difference), intent(in) :: difference
    integer(c_int32_t), intent(in) :: mode
    integer(c_int32_t), intent(in) :: kind_code
    character(len=*), intent(in) :: pattern
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    integer(c_int32_t), intent(in) :: calc
    integer(c_int64_t), intent(in) :: decimals
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'difference', 'mode', &
      'kind_code', 'pattern', 'pattern', 'day_seconds', 'week_days', 'calc', 'decimals', &
      'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_interval_interval_render_with(difference, mode, kind_code, &
        pattern // c_null_char, int(len(pattern), c_size_t), day_seconds, week_days, calc, &
        int(decimals, c_size_t), w_buf, int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine interval_interval_render_with

  subroutine interval_interval_parse(text, mode_word, no_normalize, kind_code, day_seconds, &
    week_days, result, out_mode, out_kind, stat, errmsg)
    character(len=*), intent(in) :: text
    character(len=*), intent(in) :: mode_word
    logical, intent(in) :: no_normalize
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_difference), intent(out) :: result
    integer(c_int32_t), intent(out) :: out_mode
    integer(c_int32_t), intent(out) :: out_kind
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', &
      'mode_word', 'mode_word', 'no_normalize', 'kind_code', 'day_seconds', 'week_days', &
      'result', 'out_mode', 'out_kind']
        w_code = c_interval_interval_parse(text // c_null_char, int(len(text), c_size_t), &
          mode_word // c_null_char, int(len(mode_word), c_size_t), &
          merge(1_c_int32_t, 0_c_int32_t, no_normalize), kind_code, day_seconds, week_days, &
          result, out_mode, out_kind, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_parse

  subroutine interval_interval_parse_words(text, mode_word, no_normalize, kind_code, &
    day_seconds, week_days, settings, result, out_mode, out_kind, stat, errmsg)
    character(len=*), intent(in) :: text
    character(len=*), intent(in) :: mode_word
    logical, intent(in) :: no_normalize
    integer(c_int32_t), intent(in) :: kind_code
    integer(c_int64_t), intent(in) :: day_seconds
    integer(c_int64_t), intent(in) :: week_days
    type(rm_settings), intent(in) :: settings
    type(rm_difference), intent(out) :: result
    integer(c_int32_t), intent(out) :: out_mode
    integer(c_int32_t), intent(out) :: out_kind
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', &
      'mode_word', 'mode_word', 'no_normalize', 'kind_code', 'day_seconds', 'week_days', &
      'settings', 'result', 'out_mode', 'out_kind']
        w_code = c_interval_interval_parse_words(text // c_null_char, int(len(text), c_size_t), &
          mode_word // c_null_char, int(len(mode_word), c_size_t), &
          merge(1_c_int32_t, 0_c_int32_t, no_normalize), kind_code, day_seconds, week_days, &
          settings%ptr, result, out_mode, out_kind, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine interval_interval_parse_words

  subroutine date_set_datevalue_from_civil(zone, fields, prefer_dst, result, stat, errmsg)
    character(len=*), intent(in) :: zone
    type(rm_datetime), intent(in) :: fields
    logical, intent(in) :: prefer_dst
    type(rm_datevalue), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'zone', 'zone', 'fields', &
      'prefer_dst', 'result']
    type(c_ptr) :: w_ptr
        w_code = c_date_set_datevalue_from_civil(zone // c_null_char, int(len(zone), c_size_t), &
          fields, merge(1_c_int32_t, 0_c_int32_t, prefer_dst), w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine date_set_datevalue_from_civil

  subroutine date_set_datevalue_from_utc(zone, utc, result, stat, errmsg)
    character(len=*), intent(in) :: zone
    integer(c_int64_t), intent(in) :: utc
    type(rm_datevalue), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'zone', 'zone', 'utc', &
      'result']
    type(c_ptr) :: w_ptr
        w_code = c_date_set_datevalue_from_utc(zone // c_null_char, int(len(zone), c_size_t), utc, &
          w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine date_set_datevalue_from_utc

  subroutine date_set_datevalue_in_zone(handle, zone, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    character(len=*), intent(in) :: zone
    type(rm_datevalue), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'zone', 'zone', &
      'result']
    type(c_ptr) :: w_ptr
        w_code = c_date_set_datevalue_in_zone(handle%ptr, zone // c_null_char, &
          int(len(zone), c_size_t), w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine date_set_datevalue_in_zone

  subroutine date_set_datevalue_with_field(handle, field, value, has_flag, flag, result, stat, &
    errmsg)
    type(rm_datevalue), intent(in) :: handle
    character(len=*), intent(in) :: field
    integer(c_int64_t), intent(in) :: value
    logical, intent(in) :: has_flag
    integer(c_int64_t), intent(in) :: flag
    type(rm_datevalue), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'field', &
      'field', 'value', 'has_flag', 'flag', 'result']
    type(c_ptr) :: w_ptr
        w_code = c_date_set_datevalue_with_field(handle%ptr, field // c_null_char, &
          int(len(field), c_size_t), value, merge(1_c_int32_t, 0_c_int32_t, has_flag), flag, &
          w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine date_set_datevalue_with_field

  subroutine date_set_datevalue_with_field_text(handle, field, value, has_flag, flag, result, &
    stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    character(len=*), intent(in) :: field
    integer(c_int64_t), intent(in) :: value
    logical, intent(in) :: has_flag
    integer(c_int64_t), intent(in) :: flag
    type(rm_datevalue), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'field', &
      'field', 'value', 'has_flag', 'flag', 'result']
    type(c_ptr) :: w_ptr
        w_code = c_date_set_datevalue_with_field_text(handle%ptr, field // c_null_char, &
          int(len(field), c_size_t), value, merge(1_c_int32_t, 0_c_int32_t, has_flag), flag, &
          w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine date_set_datevalue_with_field_text

  subroutine date_set_datevalue_free(handle, stat, errmsg)
    type(rm_datevalue), intent(inout) :: handle
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle']
    w_code = c_date_set_datevalue_free(handle%ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code == 0_c_int32_t) handle%ptr = c_null_ptr
  end subroutine date_set_datevalue_free

  subroutine date_set_datevalue_zone(handle, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_date_set_datevalue_zone(handle%ptr, w_buf, int(size(w_buf), c_size_t), &
        w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine date_set_datevalue_zone

  subroutine date_set_datevalue_compact(handle, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_date_set_datevalue_compact(handle%ptr, w_buf, int(size(w_buf), c_size_t), &
        w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine date_set_datevalue_compact

  subroutine date_set_datevalue_fields(handle, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
        w_code = c_date_set_datevalue_fields(handle%ptr, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine date_set_datevalue_fields

  subroutine date_set_datevalue_utc_fields(handle, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
        w_code = c_date_set_datevalue_utc_fields(handle%ptr, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine date_set_datevalue_utc_fields

  subroutine date_set_datevalue_epoch_seconds(handle, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
        w_code = c_date_set_datevalue_epoch_seconds(handle%ptr, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine date_set_datevalue_epoch_seconds

  subroutine date_set_datevalue_fields_in(handle, zone, result, stat, errmsg)
    type(rm_datevalue), intent(in) :: handle
    character(len=*), intent(in) :: zone
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'zone', 'zone', &
      'result']
        w_code = c_date_set_datevalue_fields_in(handle%ptr, zone // c_null_char, &
          int(len(zone), c_size_t), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine date_set_datevalue_fields_in

  subroutine business_calendar_new(settings, result, now, stat, errmsg)
    type(rm_settings), intent(in) :: settings
    type(rm_business_calendar), intent(out) :: result
    type(rm_datetime), intent(in), optional :: now
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'settings', 'now', &
      'result']
    type(rm_datetime) :: w_now
    type(c_ptr) :: w_ptr
    if (present(now)) then
      w_now = now
    else
      call w_clock(w_now)
    end if
        w_code = c_business_calendar_new(settings%ptr, w_now, w_ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result%ptr = w_ptr
  end subroutine business_calendar_new

  subroutine business_calendar_free(handle, stat, errmsg)
    type(rm_business_calendar), intent(inout) :: handle
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle']
    w_code = c_business_calendar_free(handle%ptr, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code == 0_c_int32_t) handle%ptr = c_null_ptr
  end subroutine business_calendar_free

  subroutine business_calendar_hours(handle, start_seconds, end_seconds, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    integer(c_int64_t), intent(out) :: start_seconds
    integer(c_int64_t), intent(out) :: end_seconds
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', &
      'start_seconds', 'end_seconds']
        w_code = c_business_calendar_hours(handle%ptr, start_seconds, end_seconds, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_calendar_hours

  subroutine business_calendar_len(handle, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
        w_code = c_business_calendar_len(handle%ptr, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_calendar_len

  subroutine business_calendar_is_empty(handle, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_business_calendar_is_empty(handle%ptr, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine business_calendar_is_empty

  subroutine business_calendar_list(handle, year, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    integer(c_int64_t), intent(in) :: year
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'year', &
      'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_business_calendar_list(handle%ptr, year, w_buf, int(size(w_buf), c_size_t), &
        w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine business_calendar_list

  subroutine business_calendar_labels_on(handle, value, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_business_calendar_labels_on(handle%ptr, value, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine business_calendar_labels_on

  subroutine business_calendar_is_working_day(handle, value, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'result']
    integer(c_int32_t) :: w_result
        w_code = c_business_calendar_is_working_day(handle%ptr, value, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine business_calendar_is_working_day

  subroutine business_calendar_is_working_moment(handle, value, check_time, result, stat, &
    errmsg)
    type(rm_business_calendar), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    logical, intent(in) :: check_time
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'check_time', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_business_calendar_is_working_moment(handle%ptr, value, &
          merge(1_c_int32_t, 0_c_int32_t, check_time), w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine business_calendar_is_working_moment

  subroutine business_calendar_next(handle, value, offset, check_time, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    integer(c_int64_t), intent(in) :: offset
    logical, intent(in) :: check_time
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'offset', 'check_time', 'result']
        w_code = c_business_calendar_next(handle%ptr, value, int(offset, c_int32_t), &
          merge(1_c_int32_t, 0_c_int32_t, check_time), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_calendar_next

  subroutine business_calendar_previous(handle, value, offset, check_time, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    integer(c_int64_t), intent(in) :: offset
    logical, intent(in) :: check_time
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'offset', 'check_time', 'result']
        w_code = c_business_calendar_previous(handle%ptr, value, int(offset, c_int32_t), &
          merge(1_c_int32_t, 0_c_int32_t, check_time), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_calendar_previous

  subroutine business_calendar_nearest(handle, value, later, result, stat, errmsg)
    type(rm_business_calendar), intent(in) :: handle
    type(rm_datetime), intent(in) :: value
    logical, intent(in) :: later
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'value', &
      'later', 'result']
        w_code = c_business_calendar_nearest(handle%ptr, value, &
          merge(1_c_int32_t, 0_c_int32_t, later), result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine business_calendar_nearest

  subroutine error_error_from_code(code, result, stat, errmsg)
    character(len=*), intent(in) :: code
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'code', 'code', 'result']
        w_code = c_error_error_from_code(code // c_null_char, int(len(code), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine error_error_from_code

  subroutine encoding_is_known(name, result, stat, errmsg)
    character(len=*), intent(in) :: name
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'name', 'name', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_encoding_is_known(name // c_null_char, int(len(name), c_size_t), w_result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine encoding_is_known

  subroutine encoding_decode(name, bytes, result, stat, errmsg)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: bytes
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'name', 'name', 'bytes', &
      'bytes', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_encoding_decode(name // c_null_char, int(len(name), c_size_t), &
        bytes // c_null_char, int(len(bytes), c_size_t), w_buf, int(size(w_buf), c_size_t), &
        w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine encoding_decode

  subroutine encoding_auto_candidates(language, result, stat, errmsg)
    character(len=*), intent(in) :: language
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'language', 'language', &
      'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_encoding_auto_candidates(language // c_null_char, int(len(language), c_size_t), &
        w_buf, int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine encoding_auto_candidates

  subroutine language_wordtable_month_of(language, word, result, stat, errmsg)
    character(len=*), intent(in) :: language
    character(len=*), intent(in) :: word
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'language', 'language', &
      'word', 'word', 'result']
        w_code = c_language_wordtable_month_of(language // c_null_char, &
          int(len(language), c_size_t), word // c_null_char, int(len(word), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine language_wordtable_month_of

  subroutine language_wordtable_weekday_of(language, word, result, stat, errmsg)
    character(len=*), intent(in) :: language
    character(len=*), intent(in) :: word
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'language', 'language', &
      'word', 'word', 'result']
        w_code = c_language_wordtable_weekday_of(language // c_null_char, &
          int(len(language), c_size_t), word // c_null_char, int(len(word), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine language_wordtable_weekday_of

  subroutine language_wordtable_ordinal(language, number, result, stat, errmsg)
    character(len=*), intent(in) :: language
    integer(c_int64_t), intent(in) :: number
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'language', 'language', &
      'number', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_language_wordtable_ordinal(language // c_null_char, &
        int(len(language), c_size_t), number, w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine language_wordtable_ordinal

  subroutine language_wordtable_to_english(language, text, names, result, stat, errmsg)
    character(len=*), intent(in) :: language
    character(len=*), intent(in) :: text
    logical, intent(in) :: names
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'language', 'language', &
      'text', 'text', 'names', 'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_language_wordtable_to_english(language // c_null_char, &
        int(len(language), c_size_t), text // c_null_char, int(len(text), c_size_t), &
        merge(1_c_int32_t, 0_c_int32_t, names), w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine language_wordtable_to_english

  subroutine navigation_weekday_from_text(language, text, result, stat, errmsg)
    character(len=*), intent(in) :: language
    character(len=*), intent(in) :: text
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'language', 'language', &
      'text', 'text', 'result']
        w_code = c_navigation_weekday_from_text(language // c_null_char, &
          int(len(language), c_size_t), text // c_null_char, int(len(text), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine navigation_weekday_from_text

  subroutine navigation_utc_seconds(zone, local, result, stat, errmsg)
    character(len=*), intent(in) :: zone
    type(rm_datetime), intent(in) :: local
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'zone', 'zone', 'local', &
      'result']
        w_code = c_navigation_utc_seconds(zone // c_null_char, int(len(zone), c_size_t), local, &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine navigation_utc_seconds

  subroutine supplied_date_text_flags(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result']
        w_code = c_supplied_date_text_flags(text // c_null_char, int(len(text), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine supplied_date_text_flags

  subroutine supplied_time_text_flags(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result']
        w_code = c_supplied_time_text_flags(text // c_null_char, int(len(text), c_size_t), result, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine supplied_time_text_flags

  subroutine parse_short_year(two_digits, rule_kind, rule_n, current_year, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: two_digits
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    integer(c_int64_t), intent(in) :: current_year
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'two_digits', &
      'rule_kind', 'rule_n', 'current_year', 'result']
        w_code = c_parse_short_year(two_digits, rule_kind, rule_n, current_year, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine parse_short_year

  subroutine parse_parse_iso_date(text, rule_kind, rule_n, result, today, stat, errmsg)
    character(len=*), intent(in) :: text
    integer(c_int32_t), intent(in) :: rule_kind
    integer(c_int32_t), intent(in) :: rule_n
    type(rm_datetime), intent(out) :: result
    type(rm_datetime), intent(in), optional :: today
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'today', &
      'rule_kind', 'rule_n', 'result']
    type(rm_datetime) :: w_today
    if (present(today)) then
      w_today = today
    else
      call w_clock(w_today)
    end if
        w_code = c_parse_parse_iso_date(text // c_null_char, int(len(text), c_size_t), w_today, &
          rule_kind, rule_n, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine parse_parse_iso_date

  subroutine parse_text_read_time_text(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result']
        w_code = c_parse_text_read_time_text(text // c_null_char, int(len(text), c_size_t), &
          result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine parse_text_read_time_text

  subroutine pattern_parse_with_pattern(handle, pattern, text, out_utc, out_offset, stat, &
    errmsg)
    type(rm_settings), intent(in) :: handle
    character(len=*), intent(in) :: pattern
    character(len=*), intent(in) :: text
    integer(c_int64_t), intent(out) :: out_utc
    integer(c_int64_t), intent(out) :: out_offset
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'pattern', &
      'pattern', 'text', 'text', 'out_utc', 'out_offset']
        w_code = c_pattern_parse_with_pattern(handle%ptr, pattern // c_null_char, &
          int(len(pattern), c_size_t), text // c_null_char, int(len(text), c_size_t), out_utc, &
          out_offset, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine pattern_parse_with_pattern

  subroutine recurrence_recurrence_frequency_text(handle, result, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_recurrence_recurrence_frequency_text(handle%ptr, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine recurrence_recurrence_frequency_text

  subroutine recurrence_recurrence_describe(handle, result, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_recurrence_recurrence_describe(handle%ptr, w_buf, int(size(w_buf), c_size_t), &
        w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine recurrence_recurrence_describe

  subroutine recurrence_recurrence_modifier_text(handle, result, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_recurrence_recurrence_modifier_text(handle%ptr, w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine recurrence_recurrence_modifier_text

  subroutine recurrence_recurrence_nth(handle, settings, n, result, found, now, stat, errmsg)
    type(rm_recurrence), intent(in) :: handle
    type(rm_settings), intent(in) :: settings
    integer(c_int64_t), intent(in) :: n
    type(rm_datetime), intent(out) :: result
    logical, intent(out) :: found
    type(rm_datetime), intent(in), optional :: now
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'settings', &
      'now', 'n', 'result', 'found']
    type(rm_datetime) :: w_now
    integer(c_int32_t) :: w_found
    if (present(now)) then
      w_now = now
    else
      call w_clock(w_now)
    end if
        w_code = c_recurrence_recurrence_nth(handle%ptr, settings%ptr, w_now, n, result, w_found, &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    found = w_found /= 0
  end subroutine recurrence_recurrence_nth

  subroutine recurrence_frequency_parse(text, stat, errmsg)
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text']
        w_code = c_recurrence_frequency_parse(text // c_null_char, int(len(text), c_size_t), &
          w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine recurrence_frequency_parse

  subroutine recurrence_frequency_text(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_recurrence_frequency_text(text // c_null_char, int(len(text), c_size_t), w_buf, &
        int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine recurrence_frequency_text

  subroutine recurrence_frequency_is_fixed_date(text, result, stat, errmsg)
    character(len=*), intent(in) :: text
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'text', 'text', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_recurrence_frequency_is_fixed_date(text // c_null_char, &
          int(len(text), c_size_t), w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine recurrence_frequency_is_fixed_date

  subroutine recurrence_shown(value, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_recurrence_shown(value, w_buf, int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine recurrence_shown

  subroutine settings_context_get(handle, name, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    character(len=*), intent(in) :: name
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'name', 'name', &
      'result', 'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_settings_context_get(handle%ptr, name // c_null_char, int(len(name), c_size_t), &
        w_buf, int(size(w_buf), c_size_t), w_needed, w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine settings_context_get

  subroutine settings_context_first_weekday(handle, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    integer(c_int32_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
        w_code = c_settings_context_first_weekday(handle%ptr, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine settings_context_first_weekday

  subroutine settings_context_us_order(handle, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_settings_context_us_order(handle%ptr, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine settings_context_us_order

  subroutine settings_context_all_hours(handle, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_settings_context_all_hours(handle%ptr, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine settings_context_all_hours

  subroutine settings_context_nearest_prefers_later(handle, result, stat, errmsg)
    type(rm_settings), intent(in) :: handle
    logical, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'handle', 'result']
    integer(c_int32_t) :: w_result
        w_code = c_settings_context_nearest_prefers_later(handle%ptr, w_result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    result = w_result /= 0
  end subroutine settings_context_nearest_prefers_later

  subroutine zone_events_seconds_of(value, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    integer(c_int64_t), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'result']
        w_code = c_zone_events_seconds_of(value, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine zone_events_seconds_of

  subroutine zone_events_fields_from(seconds, result, stat, errmsg)
    integer(c_int64_t), intent(in) :: seconds
    type(rm_datetime), intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'seconds', 'result']
        w_code = c_zone_events_fields_from(seconds, result, w_detail)
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
  end subroutine zone_events_fields_from

  subroutine text_session_shown(value, result, stat, errmsg)
    type(rm_datetime), intent(in) :: value
    character(len=:), allocatable, intent(out) :: result
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer(c_int32_t) :: w_code
    type(rm_detail) :: w_detail
    character(len=24), parameter :: w_names(*) = [character(len=24) :: 'value', 'result', &
      'result', 'result']
    character(kind=c_char), allocatable :: w_buf(:)
    integer(c_size_t) :: w_needed
    integer(c_size_t) :: w_cap
    w_cap = 256_c_size_t
    do
      allocate(w_buf(w_cap))
      w_code = c_text_session_shown(value, w_buf, int(size(w_buf), c_size_t), w_needed, &
        w_detail)
      if (w_code /= 3_c_int32_t) exit
      deallocate(w_buf)
      w_cap = max(w_needed, w_cap + 1_c_size_t)
    end do
    call w_report(w_code, w_detail, w_names, stat, errmsg)
    if (w_code /= 0_c_int32_t) return
    call w_text(w_buf, w_needed, result)
  end subroutine text_session_shown

end module ricemath_datelogic
