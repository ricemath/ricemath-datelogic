package datelogic_test

import (
	"testing"
	"time"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func TestClock(t *testing.T) {
	fixed := time.Date(2040, 2, 29, 1, 2, 3, 0, time.UTC)
	s := dl.NewSettings(dl.WithNow(fixed), dl.WithLanguage("de"), dl.WithDateOrder(dl.OrderDMY),
		dl.WithHolidays("easter"), dl.WithWorkingDay(1, 6))
	for range 2 {
		if i, err := s.Now(); err != nil || !i.Time().Equal(fixed) {
			t.Fatalf("given time: %v %v", i, err)
		}
	}
	if s.Language != "de" || s.Order != dl.OrderDMY || len(s.Holidays) != 1 || s.WorkingDay != [2]int{1, 6} {
		t.Fatalf("settings %+v", s)
	}
	before := time.Now().Unix()
	i, err := dl.NewSettings().Now()
	after := time.Now().Unix()
	if err != nil || i.EpochSeconds() < before || i.EpochSeconds() > after {
		t.Fatalf("system clock: %v %v", i, err)
	}
}
