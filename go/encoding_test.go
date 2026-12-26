package datelogic_test

import (
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

func TestEncodingBrokenInputGivesFalse(t *testing.T) {
	cases := []struct {
		name string
		in   []byte
	}{
		{"utf-8", []byte{0xC3}},
		{"utf-8", []byte{0xED, 0xA0, 0x80}},
		{"utf-8", []byte{0xEF, 0xBB, 0xBF, 0x41}},
		{"utf-16", []byte{0x41, 0}},
		{"utf-16le", []byte{0x41}},
		{"utf-16le", []byte{0x00, 0xD8}},
		{"utf-32", []byte{0xFF, 0xFE, 0, 0, 1}},
		{"ascii", []byte{0xE9}},
		{"cp037", []byte("A")},
	}
	for _, c := range cases {
		if got, ok := dl.EncodingDecode(c.name, c.in); ok {
			t.Errorf("%s %v: got %q, want failure", c.name, c.in, got)
		}
	}
	if got, ok := dl.EncodingDecode("iso-8859-5", nil); !ok || got != "" {
		t.Errorf("empty input: %q %v", got, ok)
	}
}

func TestEncodingTablesAndNames(t *testing.T) {
	cases := []struct {
		name string
		in   []byte
		want string
	}{
		{"cp1252", []byte{0xFB}, "û"},
		{"Windows-1252", []byte{0xFB}, "û"},
		{"iso-8859-5", []byte{0xE1}, "с"},
		{"cp850", []byte{0x96}, "û"},
		{"utf-16", []byte{0xFF, 0xFE, 0x41, 0}, "A"},
		{"utf-16", []byte{0xFE, 0xFF, 0, 0x41}, "A"},
		{"utf-16be", []byte{0xD8, 0x3D, 0xDE, 0x00}, "😀"},
		{"utf-32", []byte{0, 0, 0xFE, 0xFF, 0, 0, 0, 0x41}, "A"},
		{"SJIS", []byte("ok"), "ok"},
	}
	for _, c := range cases {
		if got, ok := dl.EncodingDecode(c.name, c.in); !ok || got != c.want {
			t.Errorf("%s: got %q %v, want %q", c.name, got, ok, c.want)
		}
	}
	if !dl.EncodingIsKnown(" UTF8 ") || dl.EncodingIsKnown("cp037") {
		t.Error("EncodingIsKnown wrong")
	}
	if got := dl.EncodingAutoCandidates("FR"); len(got) != 3 || got[2] != "cp1252" {
		t.Errorf("fr: %v", got)
	}
	if got := dl.EncodingAutoCandidates("xx"); len(got) != 0 {
		t.Errorf("xx: %v", got)
	}
}
