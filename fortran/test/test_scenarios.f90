! Scenario replay: dates of the scenarios of spec/features/ (read by tools/fortran_scenarios.py, with the
! results of the Rust adapter) are run through six functions of the package. Each result must be equal.
program test_scenarios
  use, intrinsic :: iso_c_binding
  use ricemath_datelogic
  implicit none
  integer :: unit, ios, families, count, n, bad, i
  integer(c_int64_t) :: f(6), want(12), got(6)
  logical :: flag
  character(len=512) :: path
  character(len=16) :: word1, word2
  type(rm_datetime) :: when
  integer :: st(6)

  call get_environment_variable('RM_SCENARIOS', path)
  if (len_trim(path) == 0) path = '../target/fortran-check/scenarios.txt'
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'test_scenarios: the scenario file is missing'
  read (unit, *) word1, families, word2, count
  n = 0
  bad = 0
  do
    read (unit, *, iostat=ios) f, want
    if (ios /= 0) exit
    n = n + 1
    when = rm_datetime(f(1), int(f(2), c_int32_t), int(f(3), c_int32_t), int(f(4), c_int32_t), &
                       int(f(5), c_int32_t), int(f(6), c_int32_t), 0, 0)
    got = 0
    call calendar_is_leap_year(f(1), flag, stat=st(1))
    if (st(1) == 0) got(1) = merge(1_c_int64_t, 0_c_int64_t, flag)
    call calendar_days_in_month(f(1), f(2), got(2), stat=st(2))
    call calendar_weekday(f(1), f(2), f(3), got(3), stat=st(3))
    call calendar_day_number(f(1), f(2), f(3), got(4), stat=st(4))
    call calendar_epoch_seconds(when, got(5), stat=st(5))
    call calendar_is_valid_date_time(when, flag, stat=st(6))
    if (st(6) == 0) got(6) = merge(1_c_int64_t, 0_c_int64_t, flag)
    do i = 1, 6
      if ((st(i) == 0) .neqv. (want(2 * i - 1) == 1)) bad = bad + 1
      if (st(i) == 0 .and. want(2 * i - 1) == 1) then
        if (got(i) /= want(2 * i)) bad = bad + 1
      end if
    end do
  end do
  close (unit)
  print '(a, i0, a, i0, a)', 'test_scenarios: ', n, ' dates from ', families, ' families'
  if (n < 300 .or. n /= count .or. families < 3 .or. bad /= 0) then
    print '(a, i0)', 'differences: ', bad
    error stop 'test_scenarios failed'
  end if
end program test_scenarios
