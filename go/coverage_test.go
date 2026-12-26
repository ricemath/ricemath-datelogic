package datelogic_test

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-datelogic/go/internal/fixture"
)

var surfaceRow = regexp.MustCompile("^\\| `([^`]+)` \\|")

func pascal(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		if p != "" {
			b.WriteString(strings.ToUpper(p[:1]) + p[1:])
		}
	}
	return b.String()
}

// TestLanguageSurfaceCoverage reads docs/language-surface.md. Each function must have a Go
// function, or a line of go/README.md must name it with a reason. "not written yet" fails.
func TestLanguageSurfaceCoverage(t *testing.T) {
	doc, err := fixture.Read("docs/language-surface.md")
	if err != nil {
		t.Fatal(err)
	}
	var src strings.Builder
	files, _ := filepath.Glob("*.go")
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		b, _ := os.ReadFile(f)
		src.Write(b)
	}
	readme, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatalf("go/README.md: %v", err)
	}
	reasons := map[string]string{}
	for _, line := range strings.Split(string(readme), "\n") {
		if m := regexp.MustCompile("^- `([^`]+)` — (.+)$").FindStringSubmatch(line); m != nil {
			reasons[m[1]] = m[2]
		}
	}
	code, rows, missing := src.String(), 0, 0
	for _, line := range strings.Split(string(doc), "\n") {
		m := surfaceRow.FindStringSubmatch(line)
		if m == nil || m[1] == "Rust path" {
			continue
		}
		rows++
		path := strings.Split(m[1], "::")
		name := pascal(path[len(path)-1])
		pats := []string{"func " + name + "(", ") " + name + "("}
		pats = append(pats, "func "+pascal(path[0])+name+"(")
		if len(path) == 3 {
			pats = append(pats, "func "+path[1]+name+"(")
		}
		found := false
		for _, p := range pats {
			found = found || strings.Contains(code, p)
		}
		if found {
			continue
		}
		reason, ok := reasons[m[1]]
		switch {
		case !ok:
			missing++
		case strings.Contains(strings.ToLower(reason), "not written yet") || strings.TrimSpace(reason) == "":
			t.Errorf("%s: reason %q is not accepted", m[1], reason)
		}
	}
	if rows < 100 {
		t.Fatalf("read only %d rows of the surface page", rows)
	}
	if missing > 0 {
		t.Errorf("%d of %d functions have no Go function and no reason in go/README.md", missing, rows)
	}
}
