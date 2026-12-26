package datelogic

// Civil calendar: port of src/calendar.rs. The calendar is the proleptic Gregorian calendar. The
// algorithms are the known day-count algorithms for this calendar (the era method).

const (
	// ShortYearWindow is the number of years before the current year at which the window of a
	// two-digit year starts.
	ShortYearWindow = 89
	// MinEpochSeconds is the epoch seconds of 0001-01-01 00:00:00.
	MinEpochSeconds int64 = minSeconds
	// MaxEpochSeconds is the epoch seconds of 9999-12-31 23:59:59.
	MaxEpochSeconds int64 = maxSeconds

	yearLimit      int64 = 1_000_000_000
	daySeconds     int64 = 86_400
	epochDayNumber int64 = 719_163
)

func mod(a, b int64) int64 { // Euclidean remainder, as rem_euclid
	r := a % b
	if r < 0 {
		r += b
	}
	return r
}

func div(a, b int64) int64 { // floor division for positive b, as div_euclid
	return (a - mod(a, b)) / b
}

func absGreater(v, limit int64) bool { return v > limit || v < -limit }

// IsLeapYear reports whether year is a leap year. Year 0 and negative years follow the same rule.
func IsLeapYear(year int64) bool {
	return mod(year, 4) == 0 && (mod(year, 100) != 0 || mod(year, 400) == 0)
}

// DaysInYear gives 366 for a leap year and 365 otherwise.
func DaysInYear(year int64) uint32 {
	if IsLeapYear(year) {
		return 366
	}
	return 365
}

// DaysInMonth gives the length of a month. A month outside 1 to 12 fails with
// KindSetInvalidArguments (argument "month").
func DaysInMonth(year, month int64) (uint32, error) {
	switch month {
	case 1, 3, 5, 7, 8, 10, 12:
		return 31, nil
	case 4, 6, 9, 11:
		return 30, nil
	case 2:
		if IsLeapYear(year) {
			return 29, nil
		}
		return 28, nil
	}
	return 0, fail(KindSetInvalidArguments, "month")
}

// DaysInAllMonths gives the 12 month lengths of a year.
func DaysInAllMonths(year int64) [12]uint32 {
	l := [12]uint32{31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31}
	if IsLeapYear(year) {
		l[1] = 29
	}
	return l
}

// ExpandShortYear gives the full year of a two-digit year, in the window that ends 10 years after
// currentYear. It fails with KindSetInvalidArguments (argument "two_digits") when the value is
// outside 0 to 99 or when currentYear is too large.
func ExpandShortYear(twoDigits, currentYear int64) (int64, error) {
	if twoDigits < 0 || twoDigits > 99 || absGreater(currentYear, yearLimit) {
		return 0, fail(KindSetInvalidArguments, "two_digits")
	}
	start := currentYear - ShortYearWindow
	return start + mod(twoDigits-start, 100), nil
}

func checkDate(year, month, day int64) error {
	if absGreater(year, yearLimit) {
		return fail(KindSetInvalidDate, "year")
	}
	length, err := DaysInMonth(year, month)
	if err != nil {
		return fail(KindSetInvalidDate, "month")
	}
	if day < 1 || day > int64(length) {
		return fail(KindSetInvalidDate, "day")
	}
	return nil
}

// DayNumber gives the day number of a date; day 1 is 0001-01-01. A date that does not exist fails
// with KindSetInvalidDate.
func DayNumber(year, month, day int64) (int64, error) {
	if err := checkDate(year, month, day); err != nil {
		return 0, err
	}
	y := year
	if month <= 2 {
		y--
	}
	era := div(y, 400)
	yoe := y - era*400
	shifted := (month + 9) % 12
	doy := (153*shifted+2)/5 + day - 1
	doe := yoe*365 + yoe/4 - yoe/100 + doy
	return era*146_097 + doe - 305, nil
}

// DateOfDayNumber gives the year, month and day of a day number. A number that is too large fails
// with KindSetInvalidArguments (argument "number").
func DateOfDayNumber(number int64) (year, month, day int64, err error) {
	if absGreater(number, yearLimit*366) {
		return 0, 0, 0, fail(KindSetInvalidArguments, "number")
	}
	z := number + 305
	era := div(z, 146_097)
	doe := z - era*146_097
	yoe := (doe - doe/1460 + doe/36_524 - doe/146_096) / 365
	doy := doe - (365*yoe + yoe/4 - yoe/100)
	sm := (5*doy + 2) / 153
	day = doy - (153*sm+2)/5 + 1
	if sm < 10 {
		month = sm + 3
	} else {
		month = sm - 9
	}
	year = yoe + era*400
	if month <= 2 {
		year++
	}
	return year, month, day, nil
}

// Weekday gives the weekday of a date, 1 = Monday to 7 = Sunday.
func Weekday(year, month, day int64) (uint32, error) {
	number, err := DayNumber(year, month, day)
	if err != nil {
		return 0, err
	}
	var shift int64
	if year < 1 {
		b := year - 1
		shift = (b/4 - div(b, 4)) - (b/100 - div(b, 100)) + (b/400 - div(b, 400))
	}
	return uint32(mod(number-1+shift, 7) + 1), nil
}

// IsValidClock reports whether the time of day is valid; 24:00:00 is valid.
func IsValidClock(hour, minute, second int64) bool {
	return (hour >= 0 && hour < 24 && minute >= 0 && minute < 60 && second >= 0 && second < 60) ||
		(hour == 24 && minute == 0 && second == 0)
}

// EpochSeconds gives the epoch seconds of a date and time in UTC. The year is 1 to 9999.
func EpochSeconds(year, month, day, hour, minute, second int64) (int64, error) {
	if year < 1 || year > 9999 {
		return 0, fail(KindSetInvalidDate, "year")
	}
	number, err := DayNumber(year, month, day)
	if err != nil {
		return 0, err
	}
	if !IsValidClock(hour, minute, second) {
		return 0, fail(KindSetInvalidTimeArgument, "hour")
	}
	s := (number-epochDayNumber)*daySeconds + hour*3600 + minute*60 + second
	if s > MaxEpochSeconds {
		return 0, fail(KindSetInvalidDate, "year")
	}
	return s, nil
}

// CivilFromEpoch gives [year, month, day, hour, minute, second] of epoch seconds.
func CivilFromEpoch(seconds int64) ([6]int64, error) {
	if seconds < MinEpochSeconds || seconds > MaxEpochSeconds {
		return [6]int64{}, fail(KindSetInvalidArguments, "seconds")
	}
	days := div(seconds, daySeconds)
	rest := mod(seconds, daySeconds)
	y, m, d, err := DateOfDayNumber(days + epochDayNumber)
	if err != nil {
		return [6]int64{}, err
	}
	return [6]int64{y, m, d, rest / 3600, rest % 3600 / 60, rest % 60}, nil
}

// IsValidDateTime reports whether the year (1 to 9999), date and time all exist.
func IsValidDateTime(year, month, day, hour, minute, second int64) bool {
	if year < 1 || year > 9999 {
		return false
	}
	length, err := DaysInMonth(year, month)
	return err == nil && day >= 1 && day <= int64(length) && IsValidClock(hour, minute, second)
}

// DayOfYear gives the ordinal day in the year, 1 to 366.
func DayOfYear(year, month, day int64) (uint32, error) {
	n, err := DayNumber(year, month, day)
	if err != nil {
		return 0, err
	}
	first, err := DayNumber(year, 1, 1)
	if err != nil {
		return 0, err
	}
	return uint32(n - first + 1), nil
}

// DateOfOrdinal gives the month and day of an ordinal day. A bad ordinal fails with
// KindSetInvalidArguments (argument "ordinal").
func DateOfOrdinal(year, ordinal int64) (month, day int64, err error) {
	if absGreater(year, yearLimit) {
		return 0, 0, fail(KindSetInvalidArguments, "year")
	}
	if ordinal < 1 || ordinal > int64(DaysInYear(year)) {
		return 0, 0, fail(KindSetInvalidArguments, "ordinal")
	}
	left := ordinal
	for i, l := range DaysInAllMonths(year) {
		if left <= int64(l) {
			return int64(i) + 1, left, nil
		}
		left -= int64(l)
	}
	return 0, 0, fail(KindSetInvalidArguments, "ordinal")
}

// NthWeekday gives the date of the n-th weekday (1 = Monday) of a month, or of the year when month
// is nil. A negative n counts from the end. It gives nil when there is no such day. A bad
// argument fails with KindSetInvalidArguments.
func NthWeekday(year, n, weekdayNumber int64, month *int64) (*[3]int64, error) {
	if year < 1 || year > 9999 {
		return nil, fail(KindSetInvalidArguments, "year")
	}
	if n == 0 {
		return nil, fail(KindSetInvalidArguments, "n")
	}
	if weekdayNumber < 1 || weekdayNumber > 7 {
		return nil, fail(KindSetInvalidArguments, "weekday_number")
	}
	firstMonth, length := int64(1), int64(DaysInYear(year))
	if month != nil {
		l, err := DaysInMonth(year, *month)
		if err != nil {
			return nil, fail(KindSetInvalidArguments, "month")
		}
		firstMonth, length = *month, int64(l)
	}
	if absGreater(n, 53) {
		return nil, nil
	}
	fw, err := Weekday(year, firstMonth, 1)
	if err != nil {
		return nil, err
	}
	first := mod(weekdayNumber-int64(fw), 7)
	var offset int64
	if n > 0 {
		offset = first + 7*(n-1)
	} else {
		offset = first + (length-1-first)/7*7 + 7*(n+1)
	}
	if offset < 0 || offset >= length {
		return nil, nil
	}
	if month != nil {
		return &[3]int64{year, *month, offset + 1}, nil
	}
	m, d, err := DateOfOrdinal(year, offset+1)
	if err != nil {
		return nil, err
	}
	return &[3]int64{year, m, d}, nil
}
