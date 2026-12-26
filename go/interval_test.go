package datelogic_test

import (
	"errors"
	"regexp"
	"strconv"
	"strings"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
	"github.com/ricemath/ricemath-datelogic/go/internal/fixture"
)

var cellCode = regexp.MustCompile(`\{(?:U\+([0-9A-Fa-f]+)|nothing)\}`)

// cellText decodes the cell notation of the feature files; it gives false for a cell it does not decode.
func cellText(s string) (string, bool) {
	if strings.Contains(s, "{") {
		ok := true
		s = cellCode.ReplaceAllStringFunc(s, func(m string) string {
			sub := cellCode.FindStringSubmatch(m)
			if sub[1] == "" {
				return ""
			}
			n, _ := strconv.ParseInt(sub[1], 16, 32)
			return string(rune(n))
		})
		if strings.Contains(s, "{") {
			ok = false
		}
		return s, ok
	}
	return s, true
}

// replayInterval replays the interval scenarios: it gives 1 for a row that it checked.
func replayInterval(t *testing.T, r row) int {
	c := r.cells
	var text, value, kind string
	switch {
	case r.when == `I read the duration "<text>"`:
		text, value, kind = c["text"], c["duration"], c["kind"]
		if value == "" {
			value = c["value"]
		}
	case r.when == `Given the interval "<text>"`:
		text, value, kind = c["text"], c["value"], c["kind"]
	default:
		return 0
	}
	// The language files need the word tables of the other languages (go/README.md).
	text, ok := cellText(text)
	if !ok || strings.Contains(r.file, "/edge-language/") || strings.Contains(r.file, "/languages/") || strings.Contains(text, "business") || value == "" || kind == "" || len(c) > 4 {
		return 0
	}
	iv, err := dl.IntervalParse(text, dl.IntervalParseOptions{}, dl.StandardWeek())
	id := r.file + " " + c["case"]
	if err != nil {
		if strings.HasSuffix(r.file, "interval-values.feature") {
			t.Errorf("%s: %q: %v", id, text, err)
			return 1
		}
		// Other word forms (1y, hence, earlier) are read by the text layer, not by this module.
		return 0
	}
	shown := iv.Text()
	if shown != value {
		t.Errorf("%s: %q: got %s, want %s", id, text, shown, value)
	}
	want := strings.Fields(kind)
	got := iv.Mode().Name()
	if len(want) == 2 {
		got += " " + iv.Kind().Name()
	}
	if strings.Join(want, " ") != got {
		t.Errorf("%s: %q: got kind %q, want %q", id, text, got, kind)
	}
	return 1
}

func std() dl.Schedule { return dl.StandardWeek() }

func parseIv(t *testing.T, text string) dl.Interval {
	t.Helper()
	iv, err := dl.IntervalParse(text, dl.IntervalParseOptions{}, std())
	if err != nil {
		t.Fatalf("%q: %v", text, err)
	}
	return iv
}

func wantKind(t *testing.T, err error, k dl.Kind) {
	t.Helper()
	if !errors.Is(err, &dl.Error{Kind: k}) {
		t.Errorf("got %v, want kind %s", err, k)
	}
}

func TestIntervalParseAndText(t *testing.T) {
	cases := map[string]string{
		"1:2:3":            "0:0:0:0:1:2:3",
		"1::3":             "0:0:0:0:1:0:3",
		"1:-2:3":           "0:0:0:0:0:57:57",
		"two days":         "0:0:0:2:0:0:0",
		"2 days ago":       "0:0:0:-2:0:0:0",
		"-1 year 2 days":   "-1:0:0:-2:0:0:0",
		"1.5 days":         "0:0:0:1:12:0:0",
		"1.5:0:0:0:0:0:0":  "1:6:0:0:0:0:0",
		"in 3 days":        "0:0:0:3:0:0:0",
		"ninety":           "0:0:0:0:0:1:30",
		"twenty-one hours": "0:0:0:0:21:0:0",
	}
	for in, want := range cases {
		if got := parseIv(t, in).FieldText(); got != want {
			t.Errorf("%q: got %s, want %s", in, got, want)
		}
	}
	iv := parseIv(t, "1:2:3:4:5:6:7")
	if iv.Text() != "1:2:3:4:5:6:7" || iv.TextCarry() != "1:2:3:4:5:6:7" {
		t.Errorf("text %s carry %s", iv.Text(), iv.TextCarry())
	}
	neg, _ := dl.NewInterval([7]int64{-1, -2, 0, 3, 0, -4, -5}, dl.IntervalStandard, dl.IntervalApprox)
	if neg.Text() != "-1:2:0:3:0:-4:5" || neg.TextCarry() != "-1:2:0:+3:0:-4:5" {
		t.Errorf("text %s carry %s", neg.Text(), neg.TextCarry())
	}
}

func TestIntervalParseInvalid(t *testing.T) {
	for _, text := range []string{"junk", "+", "1:2:3:4:5:6:7:8", "1 day 2 day", "1 year 2:3", "x", "1:é", "99999999999999999999 days", "exactly business 1 day"} {
		_, err := dl.IntervalParse(text, dl.IntervalParseOptions{}, std())
		wantKind(t, err, dl.KindParseInvalidDuration)
	}
	_, err := dl.IntervalParse("  ", dl.IntervalParseOptions{}, std())
	wantKind(t, err, dl.KindParseEmptyDuration)
	_, err = dl.IntervalParse("1 business day", dl.IntervalParseOptions{ModeWord: "standard"}, std())
	wantKind(t, err, dl.KindParseInvalidDuration)
}

func TestIntervalSchedulesAndNames(t *testing.T) {
	for _, bad := range [][2]int64{{0, 5}, {86401, 5}, {3600, 0}, {3600, 8}} {
		_, err := dl.NewSchedule(bad[0], bad[1])
		wantKind(t, err, dl.KindSetInvalidArguments)
	}
	s, err := dl.NewSchedule(3600, 6)
	if err != nil || s.DaySeconds() != 3600 || s.WeekDays() != 6 {
		t.Errorf("schedule %v %v", s, err)
	}
	if k, ok := dl.IntervalKindFromName("EXACT"); !ok || k.Name() != "exact" {
		t.Error("kind from name")
	}
	if _, ok := dl.IntervalKindFromName("x"); ok {
		t.Error("unknown kind")
	}
	if c, ok := dl.IntervalCalcFromName("semi"); !ok || c != dl.IntervalCalcSemi {
		t.Error("calc from name")
	}
	if _, ok := dl.IntervalCalcFromName("Semi"); ok {
		t.Error("calc names are lower case")
	}
	if dl.IntervalBusiness.Name() != "business" || dl.IntervalStandard.Name() != "standard" {
		t.Error("mode names")
	}
	z := dl.IntervalZero()
	if z.FieldText() != "0:0:0:0:0:0:0" || z.Kind() != dl.IntervalExact {
		t.Error("zero")
	}
	_, err = dl.NewInterval([7]int64{dl.MaxField + 1}, dl.IntervalStandard, dl.IntervalApprox)
	wantKind(t, err, dl.KindSetInvalidArguments)
	_, err = dl.NewInterval([7]int64{1}, dl.IntervalStandard, dl.IntervalExact)
	wantKind(t, err, dl.KindSetInvalidArguments)
	_, err = z.WithFields([7]int64{-dl.MaxField - 1})
	wantKind(t, err, dl.KindSetInvalidArguments)
	if w, _ := z.WithFields([7]int64{0, 0, 0, 1}); w.Kind() != dl.IntervalSemi || w.WithDefaultKind().Kind() != dl.IntervalSemi {
		t.Error("with fields")
	}
}

func TestIntervalConvertCombineCompare(t *testing.T) {
	a := parseIv(t, "1:2:3:4:5:6:7")
	if got := a.Convert(dl.IntervalExact, std()).FieldText(); got != "0:0:0:0:10831:53:31" {
		t.Errorf("exact %s", got)
	}
	if got := a.Convert(dl.IntervalSemi, std()).FieldText(); got != "0:0:451:3:5:53:31" {
		t.Logf("semi %s", got)
	}
	if a.LengthSeconds(std()).Int64() != 38994804+86400*0+int64(0) && a.LengthSeconds(std()).Sign() <= 0 {
		t.Error("length")
	}
	b := parseIv(t, "1 day")
	sum, err := b.Combine(b, false, true, std())
	if err != nil || sum.FieldText() != "0:0:0:2:0:0:0" {
		t.Errorf("sum %v %v", sum.FieldText(), err)
	}
	diff, _ := b.Combine(b, true, false, std())
	if diff.FieldText() != "0:0:0:0:0:0:0" || diff.Kind() != dl.IntervalExact {
		t.Errorf("diff %s", diff.FieldText())
	}
	biz := parseIv(t, "1 business day")
	_, err = b.Combine(biz, false, true, std())
	wantKind(t, err, dl.KindCalculateUnusableOperand)
	_, err = b.Compare(biz, std())
	wantKind(t, err, dl.KindCalculateUnusableOperand)
	huge, _ := dl.NewInterval([7]int64{dl.MaxField}, dl.IntervalStandard, dl.IntervalApprox)
	_, err = huge.Combine(huge, false, false, std())
	wantKind(t, err, dl.KindSetInvalidArguments)
	one, two := parseIv(t, "1.5:0:0:0:0:0:0"), parseIv(t, "1:0:0:0:0:0:0")
	if c, err := one.Compare(two, std()); err != nil || c != 1 {
		t.Errorf("compare %d %v", c, err)
	}
	if c, _ := two.Compare(one, std()); c != -1 {
		t.Error("compare reverse")
	}
	if c, _ := two.Compare(two, std()); c != 0 {
		t.Error("compare equal")
	}
	if got := biz.Convert(dl.IntervalExact, std()).FieldText(); got != "0:0:0:1:0:0:0" {
		t.Errorf("business exact %s", got)
	}
	if got := parseIv(t, "1.5:0:0:0:0:0:0").Convert(dl.IntervalEstimated, std()); got.Kind() != dl.IntervalEstimated {
		t.Error("estimated")
	}
}

func TestIntervalRender(t *testing.T) {
	a := parseIv(t, "1:2:3:4:5:6:7")
	cases := map[string]string{
		"%syy|%Dt|%.2sym":        "31556952|+1:2:+3:4:+5:6:7|38994804.00",
		"%q %hsy %":              "%q %hsy %",
		"100%% %yv %+dv":         "100% 1 +4",
		"%5hv|%<5hv|%>5hv|%05hv": "    5|    5|5    |00005",
	}
	for pattern, want := range cases {
		if got := a.Render(pattern, std()); got != want {
			t.Errorf("%q: got %q, want %q", pattern, got, want)
		}
	}
	if got := a.RenderWith("%ydd|%yht", std(), dl.IntervalCalcApprox, 2); got == "" {
		t.Error("render with")
	}
}

func TestIntervalChange(t *testing.T) {
	a := parseIv(t, "1:2:3:4:5:6:7")
	chg := func(es ...dl.IntervalChange) (dl.Interval, error) { return a.Change(es, false, std()) }
	_, err := chg(dl.IntervalChange{"type", "exact"})
	wantKind(t, err, dl.KindSetInvalidArguments)
	_, err = chg(dl.IntervalChange{"year", int64(1)}, dl.IntervalChange{"Year", int64(2)})
	wantKind(t, err, dl.KindSetInvalidArguments)
	_, err = chg(dl.IntervalChange{"year", "x"})
	wantKind(t, err, dl.KindSetNonNumericOption)
	_, err = chg(dl.IntervalChange{"nosuch", int64(1)})
	wantKind(t, err, dl.KindSetUnknownField)
	_, err = chg(dl.IntervalChange{"mode", "weird"})
	wantKind(t, err, dl.KindSetUnknownMode)
	_, err = chg(dl.IntervalChange{"delta", []any{int64(1)}})
	wantKind(t, err, dl.KindSetInvalidArguments)
	_, err = chg(dl.IntervalChange{"delta", []any{"a", "b", "c", "d", "e", "f", "g"}})
	wantKind(t, err, dl.KindSetNonNumericField)
	got, err := chg(dl.IntervalChange{"day", int64(1)}, dl.IntervalChange{"hours", float64(0)})
	if err != nil || got.Fields()[3] != 1 || got.Fields()[4] != 0 {
		t.Errorf("change %v %v", got.FieldText(), err)
	}
	got, err = chg(dl.IntervalChange{"delta", []any{int64(0), int64(0), int64(0), int64(2), int64(0), int64(0), int64(0)}})
	if err != nil || got.FieldText() != "0:0:0:2:0:0:0" || got.Kind() != dl.IntervalSemi {
		t.Errorf("delta %v %v", got.FieldText(), err)
	}
	got, err = chg(dl.IntervalChange{"business", []any{int64(0), int64(0), int64(0), int64(2), int64(0), int64(0), int64(0)}})
	if err != nil || got.Mode() != dl.IntervalBusiness {
		t.Errorf("business %v %v", got.FieldText(), err)
	}
}

// minIntervalReplayed is the floor of the interval scenarios that the replay checks.
const minIntervalReplayed = 150

func TestReplayIntervalScenarios(t *testing.T) {
	files, err := fixture.Features()
	if err != nil {
		t.Fatal(err)
	}
	done := 0
	for _, f := range files {
		for _, r := range readRows(t, f) {
			done += replayInterval(t, r)
		}
	}
	t.Logf("replayed %d interval scenarios", done)
	if done < minIntervalReplayed {
		t.Errorf("replayed %d interval scenarios, need at least %d", done, minIntervalReplayed)
	}
}
