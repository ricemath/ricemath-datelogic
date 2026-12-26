package datelogic_test

import (
	"testing"
	"time"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

// TestSettingsDefaultsAndOptions checks the defaults of the Rust crate and that each option
// replaces exactly one setting.
func TestSettingsDefaultsAndOptions(t *testing.T) {
	d := dl.NewSettings()
	if d.Language != "english" || d.Order != dl.OrderYMD || len(d.Holidays) != 0 || d.WorkingDay != [2]int{1, 5} {
		t.Fatalf("defaults %+v", d)
	}
	s := dl.NewSettings(dl.WithLanguage("de"))
	if s.Language != "de" || s.Order != dl.OrderYMD || s.WorkingDay != [2]int{1, 5} {
		t.Fatalf("language only %+v", s)
	}
	s = dl.NewSettings(dl.WithDateOrder(dl.OrderMDY), dl.WithHolidays("a", "b"), dl.WithWorkingDay(2, 6))
	if s.Order != dl.OrderMDY || len(s.Holidays) != 2 || s.WorkingDay != [2]int{2, 6} || s.Language != "english" {
		t.Fatalf("others %+v", s)
	}
	if _, err := dl.LanguageNames(s.Language); err != nil {
		t.Fatalf("default language has no table: %v", err)
	}
	_ = time.Now
}
