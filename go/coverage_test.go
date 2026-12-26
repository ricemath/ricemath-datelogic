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

// openModules lists each Rust module of the surface page that is not complete in go/.
// The rows DATELOGIC-GO-PORT-R01 to R10 port them.
var openModules = map[string]bool{
	"arithmetic": true, "business": true, "business_arith": true, "compare": true,
	"config": true, "date_set": true, "events": true, "format": true, "interval": true,
	"language": true, "lifecycle": true, "navigation": true, "offset_text": true,
	"one_call": true, "parse": true, "parse_text": true, "partial": true, "pattern": true,
	"recurrence": true, "serialized": true, "settings": true, "supplied": true,
	"text_session": true, "value": true, "working": true, "zone_events": true,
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
	incomplete := map[string]bool{}
	seen := map[string]bool{}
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
		seen[path[0]] = true
		if found {
			continue
		}
		if _, ok := reasons[m[1]]; !ok || openModules[path[0]] {
			incomplete[path[0]] = true
		}
		if openModules[path[0]] {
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
	for mod := range openModules {
		if !seen[mod] {
			t.Errorf("open module %q is not in the surface page", mod)
		} else if !incomplete[mod] {
			t.Errorf("module %q is in openModules but is complete: remove it", mod)
		}
	}
	if rows < 100 {
		t.Fatalf("read only %d rows of the surface page", rows)
	}
	if missing > 0 {
		t.Errorf("%d of %d functions have no Go function and no reason in go/README.md", missing, rows)
	}
}
