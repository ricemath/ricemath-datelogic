package datelogic_test

import (
	"errors"
	"testing"
	"time"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func TestTimeRoundTrip(t *testing.T) {
	zone := time.FixedZone("x", 3600)
	for _, in := range []time.Time{
		time.Date(1970, 1, 1, 0, 0, 1, 0, time.UTC),
		time.Date(2040, 2, 29, 12, 30, 45, 0, zone),
		time.Date(1, 1, 1, 0, 0, 0, 0, time.UTC),
		time.Date(9999, 12, 31, 23, 59, 59, 0, time.UTC),
	} {
		i, err := dl.FromTime(in)
		if err != nil {
			t.Fatal(err)
		}
		if out := i.Time(); !out.Equal(in) {
			t.Fatalf("%v -> %v", in, out)
		}
	}
	i, _ := dl.ParseShownUTC("1970-01-01 00:00:01 Etc/UTC")
	if i.EpochSeconds() != 1 || i.UTCFields() != [6]int64{1970, 1, 1, 0, 0, 1} {
		t.Fatalf("shown form: %v", i)
	}
}

func TestTimeRejects(t *testing.T) {
	for _, in := range []time.Time{
		time.Date(2040, 1, 1, 0, 0, 0, 5, time.UTC),
		time.Date(10000, 1, 1, 0, 0, 0, 0, time.UTC),
		time.Date(0, 12, 31, 23, 59, 59, 0, time.UTC),
	} {
		if _, err := dl.FromTime(in); !errors.Is(err, &dl.Error{Kind: dl.KindSetInvalidArguments, Arg: "t"}) {
			t.Fatalf("%v: %v", in, err)
		}
	}
}
