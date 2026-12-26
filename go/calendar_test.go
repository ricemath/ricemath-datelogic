package datelogic_test

import (
	"errors"
	"math"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func i64(v int64) *int64 { return &v }

func TestCalendarValues(t *testing.T) {
	if !dl.IsLeapYear(2000) || !dl.IsLeapYear(0) || !dl.IsLeapYear(-4) || dl.IsLeapYear(1900) || dl.IsLeapYear(-100) {
		t.Fatal("leap")
	}
	if n, _ := dl.DayNumber(1, 1, 1); n != 1 {
		t.Fatal("day number")
	}
	for number := int64(-800_000); number < 4_000_000; number += 997 {
		y, m, d, err := dl.DateOfDayNumber(number)
		if err != nil {
			t.Fatal(err)
		}
		if back, err := dl.DayNumber(y, m, d); err != nil || back != number {
			t.Fatalf("round trip %d: %d %v", number, back, err)
		}
	}
	for _, c := range []struct {
		y, m, d int64
		want    uint32
	}{{1, 1, 1, 1}, {1970, 1, 1, 4}, {2040, 2, 29, 3}, {0, 1, 1, 7}, {-1, 1, 1, 6}} {
		if w, err := dl.Weekday(c.y, c.m, c.d); err != nil || w != c.want {
			t.Fatalf("weekday %v: %d %v", c, w, err)
		}
	}
	if s, _ := dl.EpochSeconds(2040, 2, 29, 12, 34, 56); s != 2_214_131_696 {
		t.Fatal("epoch", s)
	}
	if c, _ := dl.CivilFromEpoch(-1); c != [6]int64{1969, 12, 31, 23, 59, 59} {
		t.Fatal("civil", c)
	}
	if v, _ := dl.ExpandShortYear(51, 2040); v != 1951 {
		t.Fatal("short", v)
	}
	if v, _ := dl.ExpandShortYear(50, 2040); v != 2050 {
		t.Fatal("short", v)
	}
	if v, _ := dl.DayOfYear(2040, 3, 1); v != 61 {
		t.Fatal("doy")
	}
	if m, d, _ := dl.DateOfOrdinal(2040, 60); m != 2 || d != 29 {
		t.Fatal("ordinal")
	}
	cases := []struct {
		y, n, w int64
		m       *int64
		want    *[3]int64
	}{
		{2040, 1, 3, i64(2), &[3]int64{2040, 2, 1}},
		{2040, -1, 4, i64(2), &[3]int64{2040, 2, 23}},
		{2040, 5, 4, i64(2), nil},
		{2041, 53, 2, nil, &[3]int64{2041, 12, 31}},
		{2040, -53, 1, nil, &[3]int64{2040, 1, 2}},
		{9999, -1, 5, nil, &[3]int64{9999, 12, 31}},
		{2040, math.MaxInt64, 1, nil, nil},
		{2040, math.MinInt64, 1, i64(1), nil},
	}
	for _, c := range cases {
		got, err := dl.NthWeekday(c.y, c.n, c.w, c.m)
		if err != nil || (got == nil) != (c.want == nil) || (got != nil && *got != *c.want) {
			t.Fatalf("nth %+v: %v %v", c, got, err)
		}
	}
}

func TestCalendarInvalid(t *testing.T) {
	big := int64(math.MaxInt64)
	small := int64(math.MinInt64)
	calls := map[string]struct {
		kind dl.Kind
		arg  string
		err  error
	}{}
	add := func(name string, kind dl.Kind, arg string, err error) {
		calls[name] = struct {
			kind dl.Kind
			arg  string
			err  error
		}{kind, arg, err}
	}
	_, e := dl.DaysInMonth(2040, 13)
	add("DaysInMonth", dl.KindSetInvalidArguments, "month", e)
	_, e = dl.ExpandShortYear(100, 2040)
	add("ExpandShortYear", dl.KindSetInvalidArguments, "two_digits", e)
	_, e = dl.DayNumber(2041, 2, 29)
	add("DayNumber", dl.KindSetInvalidDate, "day", e)
	_, _, _, e = dl.DateOfDayNumber(big)
	add("DateOfDayNumber", dl.KindSetInvalidArguments, "number", e)
	_, e = dl.Weekday(small, 1, 1)
	add("Weekday", dl.KindSetInvalidDate, "year", e)
	_, e = dl.EpochSeconds(2040, 1, 1, 24, 0, 1)
	add("EpochSeconds", dl.KindSetInvalidTimeArgument, "hour", e)
	_, e = dl.CivilFromEpoch(small)
	add("CivilFromEpoch", dl.KindSetInvalidArguments, "seconds", e)
	_, e = dl.DayOfYear(2039, 2, 29)
	add("DayOfYear", dl.KindSetInvalidDate, "day", e)
	_, _, e = dl.DateOfOrdinal(2040, 367)
	add("DateOfOrdinal", dl.KindSetInvalidArguments, "ordinal", e)
	_, e = dl.NthWeekday(2041, 0, 3, i64(5))
	add("NthWeekday", dl.KindSetInvalidArguments, "n", e)
	for name, c := range calls {
		var de *dl.Error
		if !errors.As(c.err, &de) || de.Kind != c.kind || de.Arg != c.arg {
			t.Errorf("%s: got %v want %s/%s", name, c.err, c.kind, c.arg)
		}
		if !errors.Is(c.err, &dl.Error{Kind: c.kind}) {
			t.Errorf("%s: errors.Is", name)
		}
	}
	if dl.IsValidDateTime(big, small, big, 0, 0, 0) || dl.IsValidClock(24, 0, 1) || dl.IsValidDateTime(0, 1, 1, 0, 0, 0) {
		t.Fatal("validity")
	}
	if !dl.IsValidDateTime(9999, 12, 31, 24, 0, 0) {
		t.Fatal("validity ok")
	}
	if dl.DaysInYear(1900) != 365 || dl.DaysInAllMonths(2040)[1] != 29 {
		t.Fatal("lengths")
	}
}
