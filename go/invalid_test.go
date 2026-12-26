package datelogic_test

import (
	"errors"
	"math"
	"testing"
	"time"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

// TestInvalidInputs gives one invalid input to each public function that can fail. The caller
// gets the kind and the argument name, and the process does not stop.
func TestInvalidInputs(t *testing.T) {
	one := int64(13)
	cases := []struct {
		name string
		call func() error
		kind dl.Kind
		arg  string
	}{
		{"DaysInMonth", func() error { _, e := dl.DaysInMonth(2040, 0); return e }, dl.KindSetInvalidArguments, "month"},
		{"ExpandShortYear", func() error { _, e := dl.ExpandShortYear(100, 2040); return e }, dl.KindSetInvalidArguments, "two_digits"},
		{"DayNumber", func() error { _, e := dl.DayNumber(2040, 13, 1); return e }, dl.KindSetInvalidDate, "month"},
		{"DateOfDayNumber", func() error { _, _, _, e := dl.DateOfDayNumber(math.MaxInt64); return e }, dl.KindSetInvalidArguments, "number"},
		{"Weekday", func() error { _, e := dl.Weekday(2040, 2, 30); return e }, dl.KindSetInvalidDate, "day"},
		{"EpochSeconds", func() error { _, e := dl.EpochSeconds(2040, 1, 1, 25, 0, 0); return e }, dl.KindSetInvalidTimeArgument, "hour"},
		{"CivilFromEpoch", func() error { _, e := dl.CivilFromEpoch(math.MaxInt64); return e }, dl.KindSetInvalidArguments, "seconds"},
		{"DayOfYear", func() error { _, e := dl.DayOfYear(0, 1, 1); return e }, dl.KindSetInvalidDate, "year"},
		{"DateOfOrdinal", func() error { _, _, e := dl.DateOfOrdinal(2041, 366); return e }, dl.KindSetInvalidArguments, "ordinal"},
		{"NthWeekday", func() error { _, e := dl.NthWeekday(2040, 1, 8, nil); return e }, dl.KindSetInvalidArguments, "weekday_number"},
		{"FromEpochSeconds", func() error { _, e := dl.FromEpochSeconds(math.MaxInt64); return e }, dl.KindSetInvalidArguments, "seconds"},
		{"ParseShownUTC", func() error { _, e := dl.ParseShownUTC("nonsense"); return e }, dl.KindParseUnrecognized, "text"},
		{"FromTime", func() error { _, e := dl.FromTime(time.Date(2040, 1, 1, 0, 0, 0, 5, time.UTC)); return e }, dl.KindSetInvalidArguments, "t"},
		{"CanonicalZone", func() error { _, e := dl.CanonicalZone("No/Such"); return e }, dl.KindConvertUnknownZone, "name"},
		{"LanguageNames", func() error { _, e := dl.LanguageNames("klingon"); return e }, dl.KindSetUnknownOption, "language"},
		{"Settings.Now", func() error {
			_, e := dl.NewSettings(dl.WithNow(time.Date(20000, 1, 1, 0, 0, 0, 0, time.UTC))).Now()
			return e
		}, dl.KindSetInvalidArguments, "t"},
	}
	_ = one
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			err := c.call()
			var e *dl.Error
			if !errors.As(err, &e) {
				t.Fatalf("want *Error, got %v", err)
			}
			if e.Kind != c.kind || e.Arg != c.arg {
				t.Fatalf("got %s/%s, want %s/%s", e.Kind, e.Arg, c.kind, c.arg)
			}
		})
	}
}
