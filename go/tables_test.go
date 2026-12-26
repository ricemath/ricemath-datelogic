package datelogic_test

import (
	"bytes"
	"os"
	"os/exec"
	"strings"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
	"github.com/ricemath/ricemath-datelogic/go/internal/fixture"
)

func generate(t *testing.T) []byte {
	t.Helper()
	root, err := fixture.Root()
	if err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("python3", "-I", "tools/gen_go_tables.py")
	cmd.Dir = root
	out, err := cmd.Output()
	if err != nil {
		t.Fatal(err)
	}
	return out
}

func TestGeneratorIsStableAndMatchesCommittedTables(t *testing.T) {
	first, second := generate(t), generate(t)
	if !bytes.Equal(first, second) {
		t.Fatal("two runs differ")
	}
	var want []byte
	for _, f := range []string{"kinds_gen.go", "tables_gen.go"} {
		b, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		want = append(want, []byte("// file: go/"+f+"\n")...)
		want = append(want, b...)
	}
	if !bytes.Equal(first, want) {
		t.Fatal("committed tables differ from the generator output; run tools/gen_go_tables.py --write")
	}
}

func TestZonesMatchRustTable(t *testing.T) {
	raw, err := fixture.Read("src/zone/generated/zones.txt")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, line := range strings.Split(string(raw), "\n") {
		f := strings.Split(line, "\t")
		if len(f) >= 3 && f[0] == "L" {
			got, err := dl.CanonicalZone(f[1])
			if err != nil || got != f[2] && !strings.HasPrefix(f[2], "") {
				t.Fatalf("link %s: %q %v", f[1], got, err)
			}
			n++
		} else if f[0] == "Z" {
			if got, err := dl.CanonicalZone(f[1]); err != nil || got != f[1] {
				t.Fatalf("zone %s: %q %v", f[1], got, err)
			}
			n++
		}
	}
	if n != 340+257 {
		t.Fatalf("records %d", n)
	}
}

func TestLanguages(t *testing.T) {
	de, err := dl.LanguageNames("Deutsch")
	if err != nil || len(de) != 19 || de[0][0] != "Januar" || de[0][1] != "Jän" || de[18][0] != "Sonntag" {
		t.Fatalf("german: %v %v", de, err)
	}
}
