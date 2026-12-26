package datelogic_test

import (
	"errors"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func TestRejectedInputGivesTypedError(t *testing.T) {
	_, err := dl.ParseShownUTC("2041-02-29 00:00:00 Etc/UTC")
	var e *dl.Error
	if !errors.Is(err, &dl.Error{Kind: dl.KindParseInvalidDate}) || !errors.As(err, &e) {
		t.Fatalf("err = %v", err)
	}
	if e.Kind != dl.KindParseInvalidDate || e.Arg != "text" {
		t.Fatalf("kind %q arg %q", e.Kind, e.Arg)
	}
	if errors.Is(err, &dl.Error{Kind: dl.KindParseEmpty}) {
		t.Fatal("matched a wrong kind")
	}
	for _, bad := range []string{"", "x", "2040-02-29 00:00:00 Mars/Base", "2040-13-01 00:00:00 Etc/UTC"} {
		if _, err := dl.ParseShownUTC(bad); err == nil {
			t.Fatalf("%q accepted", bad)
		}
	}
	if _, err := dl.FromEpochSeconds(253402300800); !errors.Is(err, &dl.Error{Kind: dl.KindSetInvalidArguments}) {
		t.Fatalf("err = %v", err)
	}
	if _, err := dl.CanonicalZone("Mars/Base"); !errors.Is(err, &dl.Error{Kind: dl.KindConvertUnknownZone, Arg: "name"}) {
		t.Fatalf("err = %v", err)
	}
	if _, err := dl.LanguageNames("klingon"); err == nil {
		t.Fatal("unknown language accepted")
	}
}
