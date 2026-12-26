program example
  use ricemath_datelogic
  implicit none
  integer(rm_int64) :: days
  call calendar_days_in_month(2040_rm_int64, 2_rm_int64, days)
  print '(a, i0)', 'days: ', days
end program example
