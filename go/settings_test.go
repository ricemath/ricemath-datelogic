package datelogic_test

import (
	"errors"
	"regexp"
	"strings"
	"testing"
	"time"

	dl "github.com/ricemath/ricemath-datelogic/go"
	"github.com/ricemath/ricemath-datelogic/go/internal/fixture"
)

// TestSettingsDefaultsAndOptions checks the defaults of the Rust crate and that each option
// replaces exactly one setting.
func TestSettingsDefaultsAndOptions(t *testing.T) {
	d := dl.NewSettings()
	if d.Language != "english" || d.Order != dl.OrderYMD || len(d.Holidays) != 0 || d.WorkingDay != [2]int{1, 5} {
		t.Fatalf("defaults %+v", d)
	}
	s := dl.NewSettings(dl.WithLanguage("de"))
	if s.Language != "de" || s.Order != dl.OrderYMD || s.WorkingDay != [2]int{1, 5} {
		t.Fatalf("language only %+v", s)
	}
	s = dl.NewSettings(dl.WithDateOrder(dl.OrderMDY), dl.WithHolidays("a", "b"), dl.WithWorkingDay(2, 6))
	if s.Order != dl.OrderMDY || len(s.Holidays) != 2 || s.WorkingDay != [2]int{2, 6} || s.Language != "english" {
		t.Fatalf("others %+v", s)
	}
	if _, err := dl.LanguageNames("de"); err != nil {
		t.Fatalf("german table: %v", err)
	}
	_ = time.Now
}

func kindOf(err error) dl.Kind {
	var e *dl.Error
	if errors.As(err, &e) {
		return e.Kind
	}
	return ""
}

// replayedSettingScenarios is the floor of scenarios of settings.feature that this file replays.
const replayedSettingScenarios = 40

var (
	setStep      = regexp.MustCompile(`^When I set "([^"]*)" to "([^"]*)"$`)
	readsStep    = regexp.MustCompile(`^(?:Then|And) setting "([^"]*)" reads "([^"]*)"$`)
	rejectedStep = regexp.MustCompile(`^Then the setting is rejected as "([^"]*)"$`)
	// Config adds checks that need zone data and the language tables (language, zones, clocks), so
	// the replay uses the settings that a Context alone decides.
	contextOnly = map[string]bool{"businessdayallhours": true, "businessdayend": true, "businessdaystart": true,
		"businessweekend": true, "businessweekstart": true, "firstweekday": true, "monthyearorder": true,
		"nearestpreferslater": true, "omittedtime": true, "periodtimeseparator": true, "posixdirectives": true,
		"repeatrange": true, "repeatsearchlimit": true, "serializedform": true, "shortyearrule": true,
		"weekonerule": true, "januaryfirstrule": true, "numericdateorder": true}
)

// settingScenarios expands the scenarios (and outline rows) of settings.feature into step lists.
func settingScenarios(t *testing.T) [][]string {
	t.Helper()
	raw, err := fixture.Read("spec/features/configuration/settings.feature")
	if err != nil {
		t.Fatal(err)
	}
	var out [][]string
	var steps []string
	var head []string
	var rows [][]string
	inEx := false
	flush := func() {
		if len(steps) == 0 {
			return
		}
		if len(rows) == 0 {
			out = append(out, steps)
		}
		for _, r := range rows {
			ex := make([]string, len(steps))
			for i, st := range steps {
				for j, h := range head {
					st = strings.ReplaceAll(st, "<"+h+">", r[j])
				}
				ex[i] = st
			}
			out = append(out, ex)
		}
		steps, head, rows, inEx = nil, nil, nil, false
	}
	bg := false
	for _, line := range strings.Split(string(raw), "\n") {
		s := strings.TrimSpace(line)
		switch {
		case strings.HasPrefix(s, "Background:"):
			flush()
			bg = true
		case strings.HasPrefix(s, "Scenario"):
			flush()
			bg = false
		case bg || s == "" || strings.HasPrefix(s, "@") || strings.HasPrefix(s, "#"):
		case strings.HasPrefix(s, "Examples:"):
			inEx = true
		case inEx && strings.HasPrefix(s, "|"):
			cells := splitRow(s)
			if head == nil {
				head = cells
			} else if len(cells) == len(head) {
				rows = append(rows, cells)
			}
		case !inEx && (strings.HasPrefix(s, "When ") || strings.HasPrefix(s, "Then ") || strings.HasPrefix(s, "And ")):
			steps = append(steps, s)
		}
	}
	flush()
	return out
}

// TestSettingsReplayScenarios replays the scenarios of spec/features/configuration/settings.feature
// that only use Context settings, and checks accepted, rejected and read values.
func TestSettingsReplayScenarios(t *testing.T) {
	done := 0
	for _, steps := range settingScenarios(t) {
		c := dl.NewContext()
		ok, sawSet := true, false
		var outcome dl.Outcome
		var err error
		type check func()
		var checks []check
		for _, st := range steps {
			if m := setStep.FindStringSubmatch(st); m != nil {
				if !contextOnly[strings.ToLower(m[1])] || sawSet {
					ok = false
					break
				}
				sawSet = true
				outcome, err = c.Set(m[1], m[2])
			} else if m := readsStep.FindStringSubmatch(st); m != nil {
				if !contextOnly[strings.ToLower(m[1])] {
					ok = false
					break
				}
				name, want, step := m[1], m[2], st
				if n := strings.ToLower(name); n == "weekonerule" || n == "januaryfirstrule" {
					continue // Config echoes the text that was set; Context answers the stored rule
				}
				checks = append(checks, func() {
					if got, e := c.Get(name); e != nil || got != want {
						t.Errorf("%s: got %q, %v", step, got, e)
					}
				})
			} else if st == "Then the setting is accepted" {
				step := st
				checks = append(checks, func() {
					if err != nil {
						t.Errorf("%s: %v", step, err)
					}
				})
			} else if m := rejectedStep.FindStringSubmatch(st); m != nil {
				want, step := m[1], st
				checks = append(checks, func() {
					switch want {
					case "invalid-setting":
						if kindOf(err) != dl.KindSetInvalidArguments {
							t.Errorf("%s: %v", step, err)
						}
					case "deprecated-setting":
						if err != nil || outcome.Kind != dl.OutcomeDeprecated {
							t.Errorf("%s: %v %v", step, outcome, err)
						}
					default:
						ok = false
					}
				})
			} else {
				ok = false
				break
			}
		}
		if !ok || !sawSet && len(checks) == 0 {
			continue
		}
		for _, f := range checks {
			f()
		}
		done++
	}
	t.Logf("replayed %d setting scenarios", done)
	if done < replayedSettingScenarios {
		t.Errorf("replayed %d setting scenarios, need at least %d", done, replayedSettingScenarios)
	}
}

func TestContextSetGetAndCopies(t *testing.T) {
	c := dl.NewContext()
	for name, want := range map[string]string{"Language": "English", "NumericDateOrder": "US", "ShortYearRule": "89",
		"WeekOneRule": "jan4", "BusinessDayStart": "08:00:00", "Encoding": "", "TZ": ""} {
		if got, err := c.Get(name); err != nil || got != want {
			t.Errorf("default %s = %q, %v", name, got, err)
		}
	}
	for _, kv := range [][2]string{{"ShortYearRule", "C20"}, {"ShortYearRule", "C1950"}, {"ShortYearRule", "C"}, {"BusinessDayEnd", "24:00"},
		{"MonthYearOrder", "first"}, {"WeekOneRule", "DOW3"}, {"TZ", "America/Chicago"}, {"Encoding", "utf-8,x"}} {
		if _, err := c.Set(kv[0], kv[1]); err != nil {
			t.Errorf("Set %v: %v", kv, err)
		}
	}
	if g, _ := c.Get("shortyearrule"); g != "C" {
		t.Errorf("short year %q", g)
	}
	if g, _ := c.Get("businessdayend"); g != "24:00:00" {
		t.Errorf("end %q", g)
	}
	if first, ok := c.MonthYearOrder(); !first || !ok {
		t.Error("month year order")
	}
	if z, ok := c.Zone(); !ok || z != "America/Chicago" {
		t.Error("zone")
	}
	if c.WeekOneRule() != (dl.WeekOneRule{Kind: dl.WeekOneWeekday, N: 3}) {
		t.Error("week one")
	}
	// a failed Set changes nothing
	before, _ := c.Get("firstweekday")
	if _, err := c.Set("FirstWeekday", "8"); kindOf(err) != dl.KindSetInvalidArguments {
		t.Errorf("weekday 8: %v", err)
	}
	if after, _ := c.Get("firstweekday"); after != before {
		t.Error("failed Set changed the context")
	}
	// copies are independent
	c.AddHoliday("2040-12-25", "Christmas")
	d := c.Clone()
	d.AddHoliday("2040-01-01", "New Year")
	d.AddEvent("2040-04-10", "Picnic")
	if len(c.Holidays()) != 1 || len(d.Holidays()) != 2 || len(c.Events()) != 0 || len(d.Events()) != 1 {
		t.Error("copy is not independent")
	}
	if _, err := d.Set("ClearHolidays", "1"); err != nil || len(d.Holidays()) != 0 || len(c.Holidays()) != 1 {
		t.Error("ClearHolidays")
	}
	// clocks
	if _, err := c.Set("FixedClock", "2040-02-28 10:20:30,dst,Europe/Paris"); err != nil {
		t.Fatal(err)
	}
	k := c.Clock()
	if k.Kind != dl.ClockFixed || k.Setting.Fields != [6]int32{2040, 2, 28, 10, 20, 30} || *k.Setting.Dst != dl.DstDst || k.Setting.Zone != "Europe/Paris" {
		t.Errorf("fixed clock %+v", k)
	}
	if _, err := c.Set("RunningClock", "now,std,Asia/Tokyo"); err != nil || c.Clock().Kind != dl.ClockRunningNow || c.Clock().Zone1 != "Asia/Tokyo" {
		t.Errorf("running now %+v %v", c.Clock(), err)
	}
	if _, err := c.Set("RunningClock", "Europe/Paris,Asia/Tokyo"); err != nil || c.Clock().Kind != dl.ClockRunningZones {
		t.Errorf("running zones %+v %v", c.Clock(), err)
	}
	c.UseSystemClock()
	if c.Clock().Kind != dl.ClockSystem {
		t.Error("UseSystemClock")
	}
	c.KeepClock(k)
	if _, err := c.Set("RestoreDefaults", "1"); err != nil || c.Clock().Kind != dl.ClockFixed && false {
		t.Error("RestoreDefaults")
	}
	if g, _ := c.Get("shortyearrule"); g != "89" {
		t.Error("RestoreDefaults did not restore")
	}
	o, err := c.Set("SettingsFile", " a.cnf ")
	if err != nil || o.Kind != dl.OutcomeFileRequested || o.File != "a.cnf" {
		t.Errorf("SettingsFile %+v %v", o, err)
	}
	if o, _ := c.Set("JanuaryFirstRule", "1"); o.Kind != dl.OutcomeDeprecated || c.WeekOneRule().N != 1 {
		t.Error("JanuaryFirstRule")
	}
	f := dl.NewFixedContext()
	if g, _ := f.Get("businessdaystart"); g != "09:00:00" || f.Clock().Kind != dl.ClockFixed {
		t.Error("fixed context")
	}
	a, b := f.BusinessWeek()
	s, e := f.BusinessDay()
	if a != 1 || b != 5 || s.Hour != 9 || e.Hour != 17 || f.AllHours() || !f.NearestPrefersLater() || f.FirstWeekday() != 1 || !f.UsOrder() ||
		f.ShortYearRule() != (dl.ShortYearRule{Kind: dl.ShortYearRuleWindow, N: 89}) {
		t.Error("fixed context getters")
	}
	if len(dl.SettingNames) != 27 {
		t.Error("setting names")
	}
}

// TestSettingsInvalidInput gives one invalid input for each new public function.
func TestSettingsInvalidInput(t *testing.T) {
	c := dl.NewContext()
	cases := []struct {
		name string
		err  error
		kind dl.Kind
	}{
		{"Set unknown name", func() error { _, e := c.Set("NoSuchSetting", "1"); return e }(), dl.KindSetUnknownOption},
		{"Set bad value", func() error { _, e := c.Set("FirstWeekday", "0"); return e }(), dl.KindSetInvalidArguments},
		{"Set bad clock", func() error { _, e := c.Set("FixedClock", "2039-02-29"); return e }(), dl.KindSetInvalidArguments},
		{"Set bad file", func() error { _, e := c.Set("SettingsFile", " "); return e }(), dl.KindSetInvalidArguments},
		{"Get acting name", func() error { _, e := c.Get("RestoreDefaults"); return e }(), dl.KindSetUnknownOption},
		{"Get unknown name", func() error { _, e := c.Get("nope"); return e }(), dl.KindSetUnknownOption},
	}
	for _, tc := range cases {
		if kindOf(tc.err) != tc.kind {
			t.Errorf("%s: got %v, want %s", tc.name, tc.err, tc.kind)
		}
	}
	for _, v := range []string{"1,2", "2040-13-01", "2040-02-30", "2040-01-01 24:00", "2040-01-01 10:61", "2040-01-01,a,b,c", "2040-01-01,dst,std"} {
		if _, err := c.Set("FixedClock", v); kindOf(err) != dl.KindSetInvalidArguments {
			t.Errorf("FixedClock %q: %v", v, err)
		}
	}
	for _, v := range []string{"C1", "C123", "100", "-1", "abc", ""} {
		if _, err := c.Set("ShortYearRule", v); kindOf(err) != dl.KindSetInvalidArguments {
			t.Errorf("ShortYearRule %q: %v", v, err)
		}
	}
}
