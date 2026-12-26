package datelogic_test

import (
	"os/exec"
	"strings"
	"testing"
)

func TestModuleIsStdlibOnly(t *testing.T) {
	out, err := exec.Command("go", "list", "-m", "-f", "{{.Path}} {{.GoVersion}}").Output()
	if err != nil {
		t.Fatal(err)
	}
	if got := strings.TrimSpace(string(out)); got != "github.com/ricemath/ricemath-datelogic/go 1.24" {
		t.Fatalf("module line %q", got)
	}
	deps, err := exec.Command("go", "list", "-deps", "-f", "{{if not .Standard}}{{.ImportPath}}{{end}}", ".").Output()
	if err != nil {
		t.Fatal(err)
	}
	if got := strings.TrimSpace(string(deps)); got != "github.com/ricemath/ricemath-datelogic/go" {
		t.Fatalf("non-standard dependencies: %q", got)
	}
}
