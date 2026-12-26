! Coverage: each function of docs/language-surface.md has a subroutine of the module and a line on
! fortran/README.md, or the page names it with a reason. "not written yet" is not a reason.
! Run from the folder fortran/ (fpm test does this).
program test_coverage
  implicit none
  character(len=*), parameter :: prefix = 'rm_datelogic_'
  character(len=:), allocatable :: source, readme
  character(len=2000) :: line
  integer :: unit, ios, rows, with_reason, failed, a, b, bars, i

  source = slurp('src/ricemath_datelogic.f90')
  readme = slurp('README.md')
  open (newunit=unit, file='../docs/language-surface.md', status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'test_coverage: docs/language-surface.md is missing'
  rows = 0
  with_reason = 0
  failed = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:3) /= '| `') cycle
    bars = 0
    do i = 1, len_trim(line)
      if (line(i:i) == '|') bars = bars + 1
    end do
    if (bars >= 6) then
      ! A row with a C name: the second cell.
      a = index(line(3:), '|') + 2
      a = a + index(line(a + 1:), '`')
      b = a + index(line(a + 1:), '`')
      if (line(a + 1:a + len(prefix)) /= prefix) then
        print '(a)', 'no C name: ' // trim(line(1:80))
        failed = failed + 1
        cycle
      end if
      rows = rows + 1
      call need(line(a + 1 + len(prefix):b - 1))
    else
      ! A row with a reason: the second cell.
      a = index(line(3:), '|') + 2
      b = index(line(a + 1:), '|') + a
      if (len_trim(line(a + 1:b - 1)) < 8 .or. index(line(a + 1:b - 1), 'not written yet') > 0) then
        print '(a)', 'no reason: ' // trim(line(1:80))
        failed = failed + 1
      end if
      with_reason = with_reason + 1
    end if
  end do
  close (unit)
  print '(a, i0, a, i0, a)', 'test_coverage: ', rows, ' functions in the module and on the page, ', with_reason, &
    ' names with a reason'
  if (failed /= 0 .or. rows < 100) error stop 'test_coverage failed'

contains

  subroutine need(name)
    character(len=*), intent(in) :: name
    if (index(source, 'subroutine ' // name // '(') == 0) then
      print '(a)', 'not in the module: ' // name
      failed = failed + 1
    end if
    if (index(readme, '`call ' // name // '(') == 0) then
      print '(a)', 'not on the page: ' // name
      failed = failed + 1
    end if
  end subroutine need

  function slurp(path) result(text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: text
    integer :: u, status, size
    open (newunit=u, file=path, status='old', action='read', access='stream', form='unformatted', iostat=status)
    if (status /= 0) error stop 'test_coverage: a file is missing: ' // path
    inquire (unit=u, size=size)
    allocate (character(len=size) :: text)
    read (u) text
    close (u)
  end function slurp

end program test_coverage
