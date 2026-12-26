package datelogic_test

import (
	"errors"
	"math"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func date3(t *testing.T, y, m, d int64, err error) [3]int64 {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return [3]int64{y, m, d}
}

// The values are the checks of the Rust unit tests of src/week.rs.
func TestWeekRules(t *testing.T) {
	r := dl.DefaultWeekRules()
	y, m, d, err := r.WeekYearStart(2024)
	if g := date3(t, y, m, d, err); g != [3]int64{2024, 1, 1} {
		t.Fatal(g)
	}
	y, m, d, err = r.WeekYearStart(2021)
	if g := date3(t, y, m, d, err); g != [3]int64{2021, 1, 4} {
		t.Fatal(g)
	}
	if n, _ := r.WeeksInYear(2020); n != 53 {
		t.Fatal(n)
	}
	if n, _ := r.WeeksInYear(2021); n != 52 {
		t.Fatal(n)
	}
	if wy, w, _ := r.WeekPair(2040, 1, 1); wy != 2039 || w != 52 {
		t.Fatal(wy, w)
	}
	y, m, d, err = r.WeekStart(2040, 53)
	if g := date3(t, y, m, d, err); g != [3]int64{2040, 12, 31} {
		t.Fatal(g)
	}
	if n, _ := r.WeekInCalendarYear(2039, 1, 1); n != 0 {
		t.Fatal(n)
	}
	if n, _ := r.WeekInCalendarYear(2040, 12, 31); n != 53 {
		t.Fatal(n)
	}
	jan1, _ := dl.NewWeekRules(1, dl.WeekOneRule{Kind: dl.WeekOneJanuary, N: 1})
	y, m, d, err = jan1.WeekYearStart(2022)
	if g := date3(t, y, m, d, err); g != [3]int64{2021, 12, 27} {
		t.Fatal(g)
	}
	dow7, _ := dl.NewWeekRules(1, dl.WeekOneRule{Kind: dl.WeekOneWeekday, N: 7})
	y, m, d, err = dow7.WeekYearStart(2023)
	if g := date3(t, y, m, d, err); g != [3]int64{2022, 12, 26} {
		t.Fatal(g)
	}
	first, _ := dl.NewWeekRules(3, dl.WeekOneRule{Kind: dl.WeekOneFirstWeekday})
	y, m, d, err = first.WeekYearStart(2023)
	if g := date3(t, y, m, d, err); g != [3]int64{2023, 1, 4} {
		t.Fatal(g)
	}
}

func TestWeekRuleParseAndBadInput(t *testing.T) {
	if r, err := dl.WeekOneRuleParse("JAN4"); err != nil || r.Kind != dl.WeekOneJanuary || r.N != 4 {
		t.Fatal(r, err)
	}
	for _, bad := range []string{"", "jan0", "jan8", "dow0", "dow8", "jan10", "first-day", "jan"} {
		if _, err := dl.WeekOneRuleParse(bad); !errors.Is(err, &dl.Error{Kind: dl.KindSetUnknownOption}) {
			t.Fatalf("%q: %v", bad, err)
		}
	}
	for _, n := range []int64{0, 8} {
		if _, err := dl.NewWeekRules(n, dl.WeekOneRule{}); err == nil {
			t.Fatal(n)
		}
	}
	r := dl.DefaultWeekRules()
	for _, year := range []int64{math.MinInt64, math.MaxInt64, 2_000_000_000, -2_000_000_000} {
		if _, err := r.WeekYearStartNumber(year); err == nil {
			t.Fatal(year)
		}
		if _, err := r.WeeksInYear(year); err == nil {
			t.Fatal(year)
		}
	}
	if _, _, err := r.WeekPair(2040, 2, 30); err == nil {
		t.Fatal("pair")
	}
	for _, w := range []int64{math.MinInt64, -1, 0, 54, math.MaxInt64} {
		if _, _, _, err := r.WeekStart(2040, w); err == nil {
			t.Fatal(w)
		}
	}
}

func TestEdgeCalendar(t *testing.T) {
	f, err := dl.CivilFields("-12-3-4 5:6:7")
	if err != nil || f != [6]int64{-12, 3, 4, 5, 6, 7} {
		t.Fatal(f, err)
	}
	for _, bad := range []string{"", "2040-1", "2040-1-2-3", "a-1-2", "2040-1-2 1:2", "1234567890-1-1"} {
		if _, err := dl.CivilFields(bad); !errors.Is(err, &dl.Error{Kind: dl.KindParseUnrecognized}) {
			t.Fatalf("%q: %v", bad, err)
		}
	}
	if s, _ := dl.WeekdayName(7); s != "Sunday" {
		t.Fatal(s)
	}
	if _, err := dl.WeekdayName(0); err == nil {
		t.Fatal("name 0")
	}
	if n, _ := dl.WeekdayNumber("tuesday"); n != 2 {
		t.Fatal(n)
	}
	if _, err := dl.WeekdayNumber("x"); err == nil {
		t.Fatal("number")
	}
	if s := dl.Shown([6]int64{2040, 3, 4, 5, 6, 7}, true); s != "2040-03-04 05:06:07" {
		t.Fatal(s)
	}
	if s := dl.Shown([6]int64{2040, 3, 4}, false); s != "2040-03-04" {
		t.Fatal(s)
	}
	o, frac, err := dl.OrdinalDate(2040, 60.5)
	if err != nil || o == nil || *o != [6]int64{2040, 2, 29, 12, 0, 0} || !frac {
		t.Fatal(o, frac, err)
	}
	if o, _, _ := dl.OrdinalDate(2041, 366); o != nil {
		t.Fatal("2041 has 365 days")
	}
	if _, _, err := dl.OrdinalDate(2040, math.NaN()); err == nil {
		t.Fatal("nan")
	}
	if n := dl.NumberedDay(1); n == nil || *n != [6]int64{1, 1, 1, 0, 0, 0} {
		t.Fatal(n)
	}
	if dl.NumberedDay(math.MaxInt64) != nil || dl.NumberedDay(-1_000_000) != nil {
		t.Fatal("out of range")
	}
	if w, err := dl.NumberedWeekday(2040, 1, 1, 1); err != nil || w == nil || *w != [6]int64{2040, 1, 2, 0, 0, 0} {
		t.Fatal(w, err)
	}
	if _, err := dl.NumberedWeekday(2040, 1, 9, 1); err == nil {
		t.Fatal("weekday 9")
	}
	if s, err := dl.WeekText(dl.DefaultWeekRules(), [6]int64{2040, 1, 1}); err != nil || s != "2039 week 52" {
		t.Fatal(s, err)
	}
	if f, err := dl.WeekStartFields(dl.DefaultWeekRules(), 2040, 53); err != nil || f != [6]int64{2040, 12, 31, 0, 0, 0} {
		t.Fatal(f, err)
	}
}

func TestCompareFieldsAndErrorFromCode(t *testing.T) {
	a, b := []int64{2040, 1, 1, 0, 0, 0}, []int64{2040, 1, 1, 0, 0, 1}
	for _, c := range []struct {
		l, r []int64
		want int
	}{{a, b, -1}, {b, a, 1}, {a, a, 0}} {
		if g, err := dl.CompareFields(c.l, c.r); err != nil || g != c.want {
			t.Fatal(g, err)
		}
	}
	if _, err := dl.CompareFields(a[:5], b); !errors.Is(err, &dl.Error{Kind: dl.KindSetInvalidArguments, Arg: "left"}) {
		t.Fatal(err)
	}
	if _, err := dl.CompareFields(a, nil); !errors.Is(err, &dl.Error{Kind: dl.KindSetInvalidArguments, Arg: "right"}) {
		t.Fatal(err)
	}
	if k, ok := dl.ErrorFromCode("set/invalid-date"); !ok || k != dl.KindSetInvalidDate {
		t.Fatal(k, ok)
	}
	if _, ok := dl.ErrorFromCode(""); ok {
		t.Fatal("empty")
	}
}
