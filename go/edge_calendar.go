package datelogic

import (
	"fmt"
	"math"
	"strconv"
	"strings"
)

var weekdayNames = [7]string{"Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"}

// EdgeCalendarCivilFields reads "Y-M-D" or "Y-M-D h:m:s" (numbers only; the year can be negative)
// as six fields. The fields are not checked. Another form fails with KindParseUnrecognized.
func EdgeCalendarCivilFields(text string) ([6]int64, error) {
	bad := fail(KindParseUnrecognized, "text")
	date, clock, hasClock := strings.Cut(text, " ")
	sign := int64(1)
	if rest, ok := strings.CutPrefix(date, "-"); ok {
		sign, date = -1, rest
	}
	number := func(part string) (int64, bool) {
		if part == "" || len(part) > 9 {
			return 0, false
		}
		for i := 0; i < len(part); i++ {
			if part[i] < '0' || part[i] > '9' {
				return 0, false
			}
		}
		n, err := strconv.ParseInt(part, 10, 64)
		return n, err == nil
	}
	parts := strings.Split(date, "-")
	if len(parts) != 3 {
		return [6]int64{}, bad
	}
	var out [6]int64
	for i, p := range parts {
		n, ok := number(p)
		if !ok {
			return [6]int64{}, bad
		}
		out[i] = n
	}
	out[0] *= sign
	if hasClock {
		pieces := strings.Split(clock, ":")
		if len(pieces) != 3 {
			return [6]int64{}, bad
		}
		for i, p := range pieces {
			n, ok := number(p)
			if !ok {
				return [6]int64{}, bad
			}
			out[3+i] = n
		}
	}
	return out, nil
}

// EdgeCalendarWeekdayName gives the English name of a weekday number (1 Monday to 7 Sunday). A
// number outside 1 to 7 fails with KindSetInvalidArguments (argument "number").
func EdgeCalendarWeekdayName(number int64) (string, error) {
	if number < 1 || number > 7 {
		return "", fail(KindSetInvalidArguments, "number")
	}
	return weekdayNames[number-1], nil
}

// EdgeCalendarWeekdayNumber gives the number (1 to 7) of an English weekday name, in any case.
// Another word fails with KindSetInvalidArguments (argument "name").
func EdgeCalendarWeekdayNumber(name string) (int64, error) {
	for i, w := range weekdayNames {
		if strings.EqualFold(w, name) {
			return int64(i) + 1, nil
		}
	}
	return 0, fail(KindSetInvalidArguments, "name")
}

// EdgeCalendarShown gives "YYYY-MM-DD", or "YYYY-MM-DD hh:mm:ss" with a clock.
func EdgeCalendarShown(fields [6]int64, withClock bool) string {
	s := fmt.Sprintf("%04d-%02d-%02d", fields[0], fields[1], fields[2])
	if withClock {
		s += fmt.Sprintf(" %02d:%02d:%02d", fields[3], fields[4], fields[5])
	}
	return s
}

// EdgeCalendarOrdinalDate gives the date of day number day of a year. A fraction of the day gives
// the clock (cut, not rounded); the bool tells that there is a fraction. A day that the year does
// not have gives nil. A number that is not finite fails with KindSetInvalidArguments (argument
// "day").
func EdgeCalendarOrdinalDate(year int64, day float64) (*[6]int64, bool, error) {
	if math.IsNaN(day) || math.IsInf(day, 0) {
		return nil, false, fail(KindSetInvalidArguments, "day")
	}
	whole := math.Floor(day)
	if whole < 1 || whole > 366 {
		return nil, false, nil
	}
	month, mday, err := DateOfOrdinal(year, int64(whole))
	if err != nil {
		return nil, false, nil
	}
	fraction := day - whole
	seconds := int64(math.Floor(fraction*86_400 + 1e-6))
	f := [6]int64{year, month, mday, seconds / 3600, seconds % 3600 / 60, seconds % 60}
	return &f, fraction > 0, nil
}

// EdgeCalendarNumberedDay gives the date of a day number, or nil outside years 1 to 9999.
func EdgeCalendarNumberedDay(number int64) *[6]int64 {
	y, m, d, err := DateOfDayNumber(number)
	if err != nil || y < 1 || y > 9999 {
		return nil
	}
	return &[6]int64{y, m, d, 0, 0, 0}
}

// EdgeCalendarNumberedWeekday gives the occurrence-th weekday of a month (of the year when month
// is 0), or nil when it does not exist. The errors are those of [NthWeekday].
func EdgeCalendarNumberedWeekday(year, month, weekday, occurrence int64) (*[6]int64, error) {
	var m *int64
	if month != 0 {
		m = &month
	}
	r, err := NthWeekday(year, occurrence, weekday, m)
	if err != nil || r == nil {
		return nil, err
	}
	return &[6]int64{r[0], r[1], r[2], 0, 0, 0}, nil
}

// EdgeCalendarWeekText gives "Y week N" for the week of a date.
func EdgeCalendarWeekText(rules WeekRules, fields [6]int64) (string, error) {
	y, w, err := rules.WeekPair(fields[0], fields[1], fields[2])
	if err != nil {
		return "", err
	}
	return fmt.Sprintf("%d week %d", y, w), nil
}

// EdgeCalendarWeekStartFields gives the first day of a week as six fields.
func EdgeCalendarWeekStartFields(rules WeekRules, year, week int64) ([6]int64, error) {
	y, m, d, err := rules.WeekStart(year, week)
	if err != nil {
		return [6]int64{}, err
	}
	return [6]int64{y, m, d, 0, 0, 0}, nil
}
