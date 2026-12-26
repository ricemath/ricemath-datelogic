! test_errors.f90: one invalid input for each function. Written by tools/gen_fortran.py; do not edit.
! Given an input that the library rejects, when a function is called, then stat is not 0, errmsg
! names the kind and the argument, and the program goes on.
program test_errors
  use, intrinsic :: iso_c_binding
  use ricemath_datelogic
  implicit none
  type(rm_settings) :: hs(2)
  type(rm_recurrence) :: hr(2)
  type(rm_datevalue) :: hd(2)
  type(rm_business_calendar) :: hb(2)
  type(rm_datetime) :: when, bad_date
  type(rm_difference) :: bad_diff
  integer(c_int64_t) :: bads(3), bad
  integer :: st, v, k, checked, failed
  logical :: ok
  character(len=200) :: message
  integer(c_int64_t) :: days
  logical :: found
  bads = [-1_c_int64_t, 1000000_c_int64_t, 2147483647_c_int64_t]
  when = rm_datetime(2040, 2, 29, 12, 0, 0, 0, 0)
  call settings_context_new(hs(1))
  call recurrence_recurrence_new(hr(1))
  call date_set_datevalue_from_utc('Etc/UTC', 0_c_int64_t, hd(1))
  call business_calendar_new(hs(1), hb(1), now=when)
  checked = 0
  failed = 0
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call calendar_is_leap_year(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_is_leap_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_days_in_year(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_days_in_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_days_in_month(bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_days_in_month'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_day_number(bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_day_number'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call calendar_date_of_day_number(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_date_of_day_number'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result(12)
      call calendar_days_in_all_months(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_days_in_all_months'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_expand_short_year(bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_expand_short_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_out_month
      integer(c_int64_t) :: o_out_day
      call calendar_date_of_ordinal(bad, bad, o_out_month, o_out_day, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_date_of_ordinal'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_out_found
      type(rm_datetime) :: o_result
      call calendar_nth_weekday(bad, bad, bad, bad, o_out_found, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_nth_weekday'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_weekday(bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_weekday'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_epoch_seconds(bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_epoch_seconds'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call calendar_civil_from_epoch(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_civil_from_epoch'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call calendar_is_valid_date_time(bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_is_valid_date_time'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call calendar_is_valid_clock(bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: calendar_is_valid_clock'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call calendar_day_of_year(bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: calendar_day_of_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call compare_compare_fields([bad], [bad], o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: compare_compare_fields'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call week_weeks_in_year(int(bad, c_int32_t), int(bad, c_int32_t), int(bad, c_int32_t), &
        bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_weeks_in_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_out_week_year
      integer(c_int64_t) :: o_out_week
      call week_week_pair(int(bad, c_int32_t), int(bad, c_int32_t), int(bad, c_int32_t), bad, &
        bad, bad, o_out_week_year, o_out_week, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_week_pair'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call week_week_start(int(bad, c_int32_t), int(bad, c_int32_t), int(bad, c_int32_t), bad, &
        bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_week_start'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call arithmetic_add_fields(bad_date, bad_diff, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_add_fields'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call instant_parse_shown_utc('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: instant_parse_shown_utc'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call instant_format_shown_utc(bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: instant_format_shown_utc'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call settings_set_language(hs(k), 'zz', stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_set_language'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call settings_set_date_order(hs(k), .false., stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_set_date_order'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call settings_context_add_holiday(hs(k), 'zz', 'zz', stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_context_add_holiday'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call settings_set_working_day(hs(k), int(bad, c_int32_t), int(bad, c_int32_t), stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_set_working_day'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call parse_parse_date_text(hs(k), 'zz', o_result, when, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: parse_parse_date_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call format_render(hs(k), bad_date, 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: format_render'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call working_step(hs(k), bad_date, bad, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: working_step'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call recurrence_recurrence_set_frequency(hr(k), hs(k), 'zz', when, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_recurrence_set_frequency'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call recurrence_set_anchor(hr(k), bad_date, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_set_anchor'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call recurrence_set_lower(hr(k), bad_date, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_set_lower'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call recurrence_set_upper(hr(k), bad_date, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_set_upper'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime), allocatable :: o_dates(:)
      call recurrence_recurrence_dates(hr(k), hs(k), bad_date, bad_date, o_dates, when, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_recurrence_dates'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call working_is_working_time(hs(k), bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: working_is_working_time'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call working_nearest(hs(k), bad_date, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: working_nearest'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call business_arith_add_business_in(hs(k), bad_date, bad_diff, int(bad, c_int32_t), &
        .false., bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_arith_add_business_in'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call business_arith_invert_business_in(hs(k), bad_date, bad_diff, int(bad, c_int32_t), &
        bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_arith_invert_business_in'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call edge_calendar_civil_fields('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: edge_calendar_civil_fields'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call edge_calendar_weekday_name(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: edge_calendar_weekday_name'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call edge_calendar_weekday_number('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: edge_calendar_weekday_number'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call edge_calendar_shown(bad_date, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: edge_calendar_shown'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      logical :: o_found
      logical :: o_has_fraction
      call edge_calendar_ordinal_date(bad, real(bad, c_double), o_result, o_found, &
        o_has_fraction, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: edge_calendar_ordinal_date'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      logical :: o_found
      call edge_calendar_numbered_day(bad, o_result, o_found, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: edge_calendar_numbered_day'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      logical :: o_found
      call edge_calendar_numbered_weekday(bad, bad, bad, bad, o_result, o_found, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: edge_calendar_numbered_weekday'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call edge_calendar_week_text(int(bad, c_int32_t), int(bad, c_int32_t), &
        int(bad, c_int32_t), bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: edge_calendar_week_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call edge_calendar_week_start_fields(int(bad, c_int32_t), int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: edge_calendar_week_start_fields'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_out_kind
      integer(c_int32_t) :: o_out_n
      call week_weekonerule_parse('zz', o_out_kind, o_out_n, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_weekonerule_parse'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call week_weekrules_week_year_start_number(int(bad, c_int32_t), int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_weekrules_week_year_start_number'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call week_weekrules_week_year_start(int(bad, c_int32_t), int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_weekrules_week_year_start'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call week_weekrules_week_in_calendar_year(int(bad, c_int32_t), int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: week_weekrules_week_in_calendar_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call arithmetic_add_interval(bad_date, bad_diff, int(bad, c_int32_t), .false., o_result, &
        stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_add_interval'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call arithmetic_invert_interval(bad_date, bad_diff, int(bad, c_int32_t), o_result, &
        stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_invert_interval'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call arithmetic_add_business(bad_date, bad_diff, int(bad, c_int32_t), .false., bad, bad, &
        bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_add_business'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call arithmetic_invert_business(bad_date, bad_diff, int(bad, c_int32_t), bad, bad, bad, &
        o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_invert_business'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call arithmetic_calcmode_from_name('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: arithmetic_calcmode_from_name'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_difference) :: o_result
      integer(c_int32_t) :: o_out_mode
      call arithmetic_difference(bad_date, bad_date, int(bad, c_int32_t), bad, bad, bad, &
        o_result, o_out_mode, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_difference'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call arithmetic_check_size(bad_diff, int(bad, c_int32_t), stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_check_size'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call arithmetic_range_interrupts(bad_diff, int(bad, c_int32_t), .false., o_result, &
        stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_range_interrupts'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call arithmetic_civil('zz', 'zz', 'zz', .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: arithmetic_civil'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call compare_compare_durations(bad_diff, bad_diff, int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: compare_compare_durations'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call compare_compare_texts('zz', 'zz', hs(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: compare_compare_texts'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call interval_calc_from_name('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: interval_calc_from_name'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_mode_name(int(bad, c_int32_t), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_mode_name'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_kind_name(int(bad, c_int32_t), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_kind_name'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call interval_kind_from_name('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: interval_kind_from_name'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_interval_field_text(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), &
        o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_field_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_interval_text(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), o_result, &
        stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_interval_text_carry(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), &
        o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_text_carry'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_difference) :: o_result
      call interval_interval_normalized(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), bad, &
        bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_normalized'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call interval_interval_length_seconds(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), &
        bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_length_seconds'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_difference) :: o_result
      integer(c_int32_t) :: o_out_kind
      call interval_interval_convert(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, bad, o_result, o_out_kind, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_convert'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_difference) :: o_result
      call interval_interval_combine(bad_diff, bad_diff, int(bad, c_int32_t), &
        int(bad, c_int32_t), .false., .false., bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_combine'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call interval_interval_compare(bad_diff, bad_diff, int(bad, c_int32_t), &
        int(bad, c_int32_t), bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_compare'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_interval_render(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), 'zz', &
        bad, bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_render'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call interval_interval_render_with(bad_diff, int(bad, c_int32_t), int(bad, c_int32_t), &
        'zz', bad, bad, int(bad, c_int32_t), bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_render_with'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_difference) :: o_result
      integer(c_int32_t) :: o_out_mode
      integer(c_int32_t) :: o_out_kind
      call interval_interval_parse('zz', 'zz', .false., int(bad, c_int32_t), bad, bad, o_result, &
        o_out_mode, o_out_kind, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_parse'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_difference) :: o_result
      integer(c_int32_t) :: o_out_mode
      integer(c_int32_t) :: o_out_kind
      call interval_interval_parse_words('zz', 'zz', .false., int(bad, c_int32_t), bad, bad, &
        hs(k), o_result, o_out_mode, o_out_kind, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: interval_interval_parse_words'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datevalue) :: o_result
      call date_set_datevalue_from_civil('zz', bad_date, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_from_civil'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datevalue) :: o_result
      call date_set_datevalue_from_utc('zz', bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_from_utc'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datevalue) :: o_result
      call date_set_datevalue_in_zone(hd(k), 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_in_zone'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datevalue) :: o_result
      call date_set_datevalue_with_field(hd(k), 'zz', bad, .false., bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_with_field'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datevalue) :: o_result
      call date_set_datevalue_with_field_text(hd(k), 'zz', bad, .false., bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_with_field_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call date_set_datevalue_zone(hd(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_zone'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call date_set_datevalue_compact(hd(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_compact'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call date_set_datevalue_fields(hd(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_fields'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call date_set_datevalue_utc_fields(hd(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_utc_fields'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call date_set_datevalue_epoch_seconds(hd(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_epoch_seconds'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call date_set_datevalue_fields_in(hd(k), 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: date_set_datevalue_fields_in'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_business_calendar) :: o_result
      call business_calendar_new(hs(k), o_result, when, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_new'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_start_seconds
      integer(c_int64_t) :: o_end_seconds
      call business_calendar_hours(hb(k), o_start_seconds, o_end_seconds, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_hours'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call business_calendar_len(hb(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_len'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call business_calendar_is_empty(hb(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_is_empty'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call business_calendar_list(hb(k), bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_list'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call business_calendar_labels_on(hb(k), bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_labels_on'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call business_calendar_is_working_day(hb(k), bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_is_working_day'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call business_calendar_is_working_moment(hb(k), bad_date, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_is_working_moment'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call business_calendar_next(hb(k), bad_date, bad, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_next'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call business_calendar_previous(hb(k), bad_date, bad, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_previous'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call business_calendar_nearest(hb(k), bad_date, .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: business_calendar_nearest'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call error_error_from_code('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: error_error_from_code'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call encoding_is_known('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: encoding_is_known'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call encoding_decode('zz', 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: encoding_decode'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call encoding_auto_candidates('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: encoding_auto_candidates'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call language_wordtable_month_of('zz', 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: language_wordtable_month_of'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call language_wordtable_weekday_of('zz', 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: language_wordtable_weekday_of'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call language_wordtable_ordinal('zz', bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: language_wordtable_ordinal'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call language_wordtable_to_english('zz', 'zz', .false., o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: language_wordtable_to_english'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call navigation_weekday_from_text('zz', 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: navigation_weekday_from_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call navigation_utc_seconds('zz', bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: navigation_utc_seconds'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call supplied_date_text_flags('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: supplied_date_text_flags'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call supplied_time_text_flags('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: supplied_time_text_flags'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call parse_short_year(bad, int(bad, c_int32_t), int(bad, c_int32_t), bad, o_result, &
        stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: parse_short_year'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call parse_parse_iso_date('zz', int(bad, c_int32_t), int(bad, c_int32_t), o_result, when, &
        stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: parse_parse_iso_date'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call parse_text_read_time_text('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: parse_text_read_time_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_out_utc
      integer(c_int64_t) :: o_out_offset
      call pattern_parse_with_pattern(hs(k), 'zz', 'zz', o_out_utc, o_out_offset, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: pattern_parse_with_pattern'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call recurrence_recurrence_frequency_text(hr(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_recurrence_frequency_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call recurrence_recurrence_describe(hr(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_recurrence_describe'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call recurrence_recurrence_modifier_text(hr(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_recurrence_modifier_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      logical :: o_found
      call recurrence_recurrence_nth(hr(k), hs(k), bad, o_result, o_found, when, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_recurrence_nth'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      call recurrence_frequency_parse('zz', stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_frequency_parse'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call recurrence_frequency_text('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_frequency_text'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call recurrence_frequency_is_fixed_date('zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_frequency_is_fixed_date'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call recurrence_shown(bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: recurrence_shown'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call settings_context_get(hs(k), 'zz', o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_context_get'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int32_t) :: o_result
      call settings_context_first_weekday(hs(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_context_first_weekday'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call settings_context_us_order(hs(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_context_us_order'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call settings_context_all_hours(hs(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_context_all_hours'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      logical :: o_result
      call settings_context_nearest_prefers_later(hs(k), o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: settings_context_nearest_prefers_later'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      integer(c_int64_t) :: o_result
      call zone_events_seconds_of(bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: zone_events_seconds_of'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      type(rm_datetime) :: o_result
      call zone_events_fields_from(bad, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .true.) then
    print '(a)', 'error: zone_events_fields_from'
    failed = failed + 1
  end if
  ok = .false.
  do v = 1, 4
    k = 1
    bad = bads(min(v, 3))
    if (v == 4) then
      k = 2
      bad = 0
    end if
    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)
    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)
    st = 0
    block
      character(len=:), allocatable :: o_result
      call text_session_shown(bad_date, o_result, stat=st)
      if (st /= 0) ok = .true.
    end block
    if (ok) exit
  end do
  checked = checked + 1
  if (ok .eqv. .false.) then
    print '(a)', 'no error: text_session_shown'
    failed = failed + 1
  end if
  ! The process goes on and a valid call still works.
  call calendar_days_in_year(2040_c_int64_t, days)
  if (days /= 366) failed = failed + 1
  ! The caller gets the kind and the argument name.
  call calendar_days_in_month(2040_c_int64_t, 13_c_int64_t, days, stat=st, errmsg=message)
  if (st /= rm_error .or. index(message, 'error: argument none') /= 1) then
    print '(a)', 'wrong message: ' // trim(message)
    failed = failed + 1
  end if
  call calendar_epoch_seconds(rm_datetime(2040, 13, 1, 0, 0, 0, 0, 0), days, stat=st, errmsg=message)
  if (st /= rm_error) failed = failed + 1
  found = .false.
  if (found) failed = failed + 1
  print '(a, i0, a)', 'test_errors: ', checked, ' functions with an invalid input'
  if (failed /= 0 .or. checked < 100) error stop 'test_errors failed'
end program test_errors
