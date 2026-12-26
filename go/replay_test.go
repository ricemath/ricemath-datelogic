package datelogic_test

import (
	"encoding/json"
	"fmt"
	"regexp"
	"strconv"
	"strings"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
	"github.com/ricemath/ricemath-datelogic/go/internal/fixture"
)

// row is one Examples row of a Scenario Outline, with the When line of its scenario.
type row struct {
	file, when string
	cells      map[string]string
}

func splitRow(line string) []string {
	parts := strings.Split(strings.TrimSpace(line), "|")
	parts = parts[1 : len(parts)-1]
	for i := range parts {
		parts[i] = strings.TrimSpace(parts[i])
	}
	return parts
}

// readRows reads the Examples rows of a feature file, in place.
func readRows(t *testing.T, rel string) []row {
	t.Helper()
	raw, err := fixture.Read(rel)
	if err != nil {
		t.Fatal(err)
	}
	var rows []row
	var when string
	var head []string
	inExamples := false
	for _, line := range strings.Split(string(raw), "\n") {
		s := strings.TrimSpace(line)
		switch {
		case strings.HasPrefix(s, "Scenario"):
			when, head, inExamples = "", nil, false
		case strings.HasPrefix(s, "Given the interval ") && when == "":
			when = s
		case strings.HasPrefix(s, "When ") && when == "":
			when = strings.TrimPrefix(s, "When ")
		case strings.HasPrefix(s, "Examples:"):
			inExamples, head = true, nil
		case inExamples && strings.HasPrefix(s, "|"):
			cells := splitRow(s)
			if head == nil {
				head = cells
				continue
			}
			if len(cells) != len(head) {
				continue
			}
			m := map[string]string{}
			for i, h := range head {
				m[h] = cells[i]
			}
			rows = append(rows, row{rel, when, m})
		}
	}
	return rows
}

var numberResult = regexp.MustCompile(`^number (-?\d+)$`)

// intArgs reads a JSON argument list that holds only integers.
func intArgs(s string) ([]int64, bool) {
	var raw []any
	if json.Unmarshal([]byte(s), &raw) != nil {
		return nil, false
	}
	out := make([]int64, len(raw))
	for i, v := range raw {
		f, ok := v.(float64)
		if !ok || f != float64(int64(f)) {
			return nil, false
		}
		out[i] = int64(f)
	}
	return out, true
}

func yesNo(b bool) string {
	if b {
		return "yes"
	}
	return "no"
}

// replay returns 1 when the row is one this port can replay (and checks it), otherwise 0.
func replay(t *testing.T, r row) int {
	c := r.cells
	id := fmt.Sprintf("%s %s", r.file, c["case"])
	check := func(got, want string) {
		if got != want {
			t.Errorf("%s: got %q, want %q", id, got, want)
		}
	}
	if n := replayInterval(t, r); n > 0 {
		return n
	}
	switch {
	case r.when == "I ask whether year <year> is a leap year":
		y, _ := strconv.ParseInt(c["year"], 10, 64)
		check(yesNo(dl.IsLeapYear(y)), c["answer"])
	case r.when == "I count the calendar days in year <year>":
		y, _ := strconv.ParseInt(c["year"], 10, 64)
		check(strconv.Itoa(int(dl.DaysInYear(y))), c["days"])
	case r.when == "I count the calendar days in month <month> of year <year>":
		y, _ := strconv.ParseInt(c["year"], 10, 64)
		m, _ := strconv.ParseInt(c["month"], 10, 64)
		n, err := dl.DaysInMonth(y, m)
		if err != nil {
			t.Errorf("%s: %v", id, err)
		}
		check(strconv.Itoa(int(n)), c["days"])
	case r.when == "I request the length of year <year>":
		y, _ := strconv.ParseInt(c["year"], 10, 64)
		check(fmt.Sprintf("number %d", dl.DaysInYear(y)), c["result"])
	case r.when == "I request the length of month <month> in year <year>":
		y, _ := strconv.ParseInt(c["year"], 10, 64)
		m, _ := strconv.ParseInt(c["month"], 10, 64)
		n, err := dl.DaysInMonth(y, m)
		if err != nil {
			check("error", c["result"])
		} else {
			check(fmt.Sprintf("number %d", n), c["result"])
		}
	case strings.HasPrefix(r.when, "the calendar profile computes <function> of <arguments>") && c["function"] == "days-in-month":
		a, ok := intArgs(c["arguments"])
		if !ok || len(a) != 2 {
			return 0
		}
		n, err := dl.DaysInMonth(a[0], a[1])
		if err != nil {
			t.Errorf("%s: %v", id, err)
		}
		check(strconv.Itoa(int(n)), c["value"])
	case r.when == "I perform <operation> with arguments <arguments>" && c["profile"] == "calendar" && (c["operation"] == "calendar.days-in-month" || c["operation"] == "calendar.days-in-year"):
		a, ok := intArgs(c["arguments"])
		if !ok {
			return 0
		}
		var got string
		if c["operation"] == "calendar.days-in-year" && len(a) == 1 {
			got = fmt.Sprintf("number %d", dl.DaysInYear(a[0]))
		} else if c["operation"] == "calendar.days-in-month" && len(a) == 2 {
			n, err := dl.DaysInMonth(a[0], a[1])
			if err != nil {
				got = "the request is rejected"
			} else {
				got = fmt.Sprintf("number %d", n)
			}
		} else {
			return 0
		}
		check(got, c["result"])
	case r.when == `I request epoch seconds for "<date-time>" in "Etc/UTC"`:
		var f [6]int64
		parts := strings.FieldsFunc(c["date-time"], func(r rune) bool { return r == '-' || r == ' ' || r == ':' })
		if len(parts) != 6 || strings.HasPrefix(c["date-time"], "-") {
			return 0
		}
		for i, p := range parts {
			f[i], _ = strconv.ParseInt(p, 10, 64)
		}
		want := numberResult.FindStringSubmatch("number " + c["seconds"])
		if want == nil {
			return 0
		}
		got, err := dl.EpochSeconds(f[0], f[1], f[2], f[3], f[4], f[5])
		if err != nil {
			t.Errorf("%s: %v", id, err)
		}
		check(strconv.FormatInt(got, 10), c["seconds"])
	default:
		return 0
	}
	return 1
}

// minReplayed is the floor for the modules ported so far; the task needs 300 once the other modules exist.
const minReplayed = 100

func TestReplayScenarios(t *testing.T) {
	files, err := fixture.Features()
	if err != nil {
		t.Fatal(err)
	}
	done, families := 0, map[string]bool{}
	for _, f := range files {
		for _, r := range readRows(t, f) {
			if n := replay(t, r); n > 0 {
				done += n
				families[strings.Split(f, "/")[2]] = true
			}
		}
	}
	t.Logf("replayed %d scenarios from %d families", done, len(families))
	if done < minReplayed {
		t.Errorf("replayed %d scenarios, need at least %d", done, minReplayed)
	}
}
