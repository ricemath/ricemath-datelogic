package datelogic_test

import (
	"errors"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func table(t *testing.T, name string) dl.WordTable {
	t.Helper()
	w, err := dl.NewWordTable(name)
	if err != nil {
		t.Fatal(err)
	}
	return w
}

func TestWordTableMonthWeekday(t *testing.T) {
	en := table(t, "English")
	for word, want := range map[string]int64{"JANUARY": 1, "sept": 9, "Dec": 12} {
		if got, err := en.MonthOf(word); err != nil || got != want {
			t.Errorf("MonthOf(%q) = %d, %v", word, got, err)
		}
	}
	if got, err := en.WeekdayOf("sun"); err != nil || got != 7 {
		t.Errorf("WeekdayOf = %d, %v", got, err)
	}
	de := table(t, "de")
	if got, err := de.MonthOf("märz"); err != nil || got != 3 {
		t.Errorf("märz = %d, %v", got, err)
	}
	if got, err := de.MonthOf("marz"); err != nil || got != 3 {
		t.Errorf("folded marz = %d, %v", got, err)
	}
}

func TestWordTableOrdinal(t *testing.T) {
	cases := []struct {
		lang string
		n    int64
		want string
	}{
		{"english", 1, "1st"}, {"english", 12, "12th"}, {"english", 22, "22nd"},
		{"german", 3, "3."}, {"norwegian", 1, "første"}, {"norwegian", 40, "40."},
		{"swedish", 1, "1:a"}, {"swedish", 11, "11:e"}, {"french", 1, "1er"}, {"french", 2, "2e"},
		{"catalan", 5, "5è"}, {"dutch", 8, "8ste"}, {"dutch", 2, "2de"}, {"romanian", 5, "a 5-a"},
		{"spanish", 5, "5o"}, {"portuguese", 5, "5º"}, {"russian", 5, "5"},
		{"turkish", 31, "otuz bir"}, {"turkish", 32, "32"}, {"italian", 1, "1o"},
	}
	for _, c := range cases {
		if got, err := table(t, c.lang).Ordinal(c.n); err != nil || got != c.want {
			t.Errorf("%s %d = %q, %v; want %q", c.lang, c.n, got, err, c.want)
		}
	}
}

func TestLanguageInvalidInput(t *testing.T) {
	if _, err := dl.NewWordTable("klingon"); !errors.Is(err, &dl.Error{Kind: dl.KindSetUnknownOption}) {
		t.Errorf("NewWordTable: %v", err)
	}
	en := table(t, "english")
	if _, err := en.MonthOf("monday"); !errors.Is(err, &dl.Error{Kind: dl.KindParseUnrecognized}) {
		t.Errorf("MonthOf: %v", err)
	}
	if _, err := en.WeekdayOf(""); !errors.Is(err, &dl.Error{Kind: dl.KindParseUnrecognized}) {
		t.Errorf("WeekdayOf: %v", err)
	}
}

func TestSuppliedFlags(t *testing.T) {
	d := map[string][2]bool{
		"2024": {false, false}, "2024-05": {true, false}, "2024-123": {true, true},
		"--05": {true, false}, "--05-06": {true, true}, "2024-W05": {true, true},
		"---06": {true, true}, "May 5": {true, true}, "": {true, true},
	}
	for in, want := range d {
		if got, err := dl.DateTextFlags(in); err != nil || got != want {
			t.Errorf("DateTextFlags(%q) = %v, %v", in, got, err)
		}
	}
	tm := map[string][3]bool{
		"noon": {true, true, true}, "10:30": {true, true, false}, "10:30:15": {true, true, true},
		"10:30.5": {true, true, true}, "5pm": {true, false, false}, "5 pm": {true, false, false},
		"12": {true, false, false}, "1230": {true, true, false}, "123456": {true, true, true},
		"2024-01-01T10:30": {true, true, false}, "": {true, true, true},
	}
	for in, want := range tm {
		if got, err := dl.TimeTextFlags(in); err != nil || got != want {
			t.Errorf("TimeTextFlags(%q) = %v, %v", in, got, err)
		}
	}
}
