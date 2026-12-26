package datelogic_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	dl "github.com/ricemath/ricemath-datelogic/go"
)

// replayedConfigScenarios is the floor of scenarios of settings.feature that go through Config.
const replayedConfigScenarios = 60

func noFiles(string) (string, error) { return "", dl.FileMissing }

func hasCode(r dl.Report, code string) bool {
	for _, d := range r.Diagnostics {
		if d == code {
			return true
		}
	}
	return false
}

// TestConfigReplayScenarios replays the scenarios of spec/features/configuration/settings.feature
// that only set and read settings, through Config with its diagnostics.
func TestConfigReplayScenarios(t *testing.T) {
	done := 0
	for _, steps := range settingScenarios(t) {
		cfg := dl.NewConfig(dl.NewContext())
		var rep dl.Report
		ok := true
		var checks []func()
		for _, st := range steps {
			if m := setStep.FindStringSubmatch(st); m != nil {
				cfg.Set(m[1], m[2], noFiles, &rep)
			} else if m := readsStep.FindStringSubmatch(st); m != nil {
				name, want, step := m[1], m[2], st
				checks = append(checks, func() {
					if got, err := cfg.GetText(name); err != nil || got != want {
						t.Errorf("%s: got %q, %v", step, got, err)
					}
				})
			} else if st == "Then the setting is accepted" {
				step := st
				checks = append(checks, func() {
					if len(rep.Diagnostics) != 0 {
						t.Errorf("%s: diagnostics %v", step, rep.Diagnostics)
					}
				})
			} else if m := rejectedStep.FindStringSubmatch(st); m != nil {
				code, step := m[1], st
				checks = append(checks, func() {
					if !hasCode(rep, code) {
						t.Errorf("%s: diagnostics %v", step, rep.Diagnostics)
					}
				})
			} else {
				ok = false
				break
			}
		}
		if !ok {
			continue
		}
		for _, f := range checks {
			f()
		}
		done++
	}
	t.Logf("replayed %d config scenarios", done)
	if done < replayedConfigScenarios {
		t.Errorf("replayed %d config scenarios, need at least %d", done, replayedConfigScenarios)
	}
}

func TestConfigDiagnostics(t *testing.T) {
	cases := []struct{ name, value, code string }{
		{"NoSuchSetting", "1", "unknown-setting"},
		{"Language", "klingon", "invalid-language"},
		{"SerializedForm", "7", "invalid-value"},
		{"Encoding", "nonsense-9", "invalid-setting"},
		{"Encoding", "utf-8,ascii,utf-8", "invalid-setting"},
		{"TZ", "Mars/Base", "invalid-zone"},
		{"TZ", "Europe/Paris", "deprecated-setting"},
		{"JanuaryFirstRule", "1", "deprecated-setting"},
		{"FixedClock", "garbage", "invalid-setting"},
		{"FixedClock", "2040-02-28-10:00:00,Mars/Base", "invalid-zone"},
		{"BusinessWeekStart", "6", "invalid-setting"},
		{"BusinessDayStart", "18", "invalid-setting"},
		{"BusinessDayStart", "x", "invalid-setting"},
		{"RepeatRange", "bogus", "invalid-setting"},
		{"SettingsFile", "none.conf", "missing-file"},
	}
	for _, c := range cases {
		cfg := dl.NewConfig(dl.NewContext())
		var rep dl.Report
		cfg.Set(c.name, c.value, noFiles, &rep)
		if !hasCode(rep, c.code) {
			t.Errorf("Set(%q,%q): diagnostics %v, want %q", c.name, c.value, rep.Diagnostics, c.code)
		}
	}
	cfg := dl.NewConfig(dl.NewContext())
	cfg.SetZoneService(false)
	for _, n := range []string{"FixedClock", "RunningClock", "TZ"} {
		var rep dl.Report
		cfg.Set(n, "2040-02-28 10:00:00", noFiles, &rep)
		if len(rep.Diagnostics) != 1 || rep.Diagnostics[0] != "needs-zone-service" {
			t.Errorf("%s without zone service: %v", n, rep.Diagnostics)
		}
	}
	if cfg.Context().Clock().Kind != dl.ClockSystem {
		t.Error("needs-zone-service must change nothing")
	}
}

func TestConfigClocks(t *testing.T) {
	cfg := dl.NewConfig(dl.NewContext())
	var rep dl.Report
	cfg.Set("FixedClock", "2040-02-28-10:20:30,Europe/Paris", noFiles, &rep)
	if len(rep.Diagnostics) != 0 || cfg.Context().Clock().Kind != dl.ClockFixed {
		t.Fatalf("fixed clock: %v", rep.Diagnostics)
	}
	if v, _ := cfg.GetTyped("FixedClock"); !v.IsNumber || v.Number != 1 {
		t.Errorf("FixedClock typed: %+v", v)
	}
	if v, _ := cfg.GetTyped("RunningClock"); v.Number != 0 {
		t.Errorf("RunningClock typed: %+v", v)
	}
	// 2024-03-31 02:30 does not exist in Paris (the clocks skip it).
	rep = dl.Report{}
	cfg.Set("FixedClock", "2024-03-31-02:30:00,Europe/Paris", noFiles, &rep)
	if !hasCode(rep, "invalid-zone") {
		t.Errorf("a skipped wall time must be rejected: %v", rep.Diagnostics)
	}
	rep = dl.Report{}
	cfg.Set("FixedClock", "now", noFiles, &rep)
	if len(rep.Diagnostics) != 0 || cfg.Context().Clock().Kind != dl.ClockSystem {
		t.Errorf("FixedClock now: %v", rep.Diagnostics)
	}
	if v, _ := cfg.GetTyped("FixedClock"); v.Number != 0 {
		t.Errorf("FixedClock typed after now: %+v", v)
	}
}

func TestConfigLoadTextAndFiles(t *testing.T) {
	files := map[string]string{
		"a.conf": "Language = french\n",
		"loop":   "SettingsFile = loop\n",
	}
	reader := func(p string) (string, error) {
		if s, ok := files[p]; ok {
			return s, nil
		}
		if p == "locked" {
			return "", dl.FileUnreadable
		}
		return "", dl.FileMissing
	}
	cfg := dl.NewConfig(dl.NewContext())
	var rep dl.Report
	cfg.LoadText("# comment\n\n*Conf\r\nFirstWeekday = 7\nSettingsFile = a.conf\n*Holidays\n2040-12-25 = Christmas\n*Events\n2040-06-01 = Launch\n*Other\nanything\n", reader, &rep)
	if rep.InvalidLine != nil || len(rep.Diagnostics) != 1 || rep.Diagnostics[0] != "unknown-section" {
		t.Fatalf("report: %+v", rep)
	}
	if got, _ := cfg.GetText("Language"); got != "french" {
		t.Errorf("language: %q", got)
	}
	if got, _ := cfg.GetText("FirstWeekday"); got != "7" {
		t.Errorf("first weekday: %q", got)
	}
	if v, _ := cfg.GetTyped("FirstWeekday"); v.IsNumber {
		t.Errorf("explicit first weekday must be text: %+v", v)
	}
	if h := cfg.Context().Holidays(); len(h) != 1 || h[0].Name != "Christmas" {
		t.Errorf("holidays: %v", h)
	}
	if e := cfg.Context().Events(); len(e) != 1 || e[0].Name != "Launch" {
		t.Errorf("events: %v", e)
	}

	rep = dl.Report{}
	cfg.LoadText("Language = german\nno equals sign\nLanguage = french\n", reader, &rep)
	if rep.InvalidLine == nil || *rep.InvalidLine != "no equals sign" {
		t.Fatalf("invalid line: %+v", rep)
	}
	if got, _ := cfg.GetText("Language"); got != "german" {
		t.Errorf("loading must stop at the invalid line: %q", got)
	}

	rep = dl.Report{}
	cfg.Set("SettingsFile", "loop", reader, &rep)
	if !hasCode(rep, "missing-file") {
		t.Errorf("nesting 16 deep: %v", rep.Diagnostics)
	}
	rep = dl.Report{}
	cfg.Set("SettingsFile", "locked", reader, &rep)
	if !hasCode(rep, "unreadable-file") {
		t.Errorf("unreadable: %v", rep.Diagnostics)
	}
}

func TestConfigTypedAndText(t *testing.T) {
	cfg := dl.NewConfig(dl.NewContext())
	var rep dl.Report
	if v, err := cfg.GetTyped("FirstWeekday"); err != nil || !v.IsNumber || v.Number != 1 {
		t.Errorf("FirstWeekday: %+v %v", v, err)
	}
	if v, err := cfg.GetTyped("Language"); err != nil || v.IsNumber || v.Text != "English" {
		t.Errorf("Language: %+v %v", v, err)
	}
	cfg.Set("BusinessDayAllHours", "1", noFiles, &rep)
	if s, _ := cfg.GetText("BusinessDayStart"); s != "00:00:00" {
		t.Errorf("all hours start: %q", s)
	}
	if v, _ := cfg.GetTyped("BusinessDayAllHours"); v.IsNumber || v.Text != "1" {
		t.Errorf("all hours typed: %+v", v)
	}
	cfg.Set("BusinessDayStart", "9", noFiles, &rep)
	if s, _ := cfg.GetText("BusinessDayStart"); s != "09:00:00" {
		t.Errorf("short time: %q", s)
	}
	cfg.Set("RepeatSearchLimit", "250", noFiles, &rep)
	if cfg.SearchLimit() != 250 {
		t.Errorf("limit %d", cfg.SearchLimit())
	}
	cfg.Set("RepeatSearchLimit", "many", noFiles, &rep)
	if cfg.SearchLimit() != 100 {
		t.Errorf("limit of a text: %d", cfg.SearchLimit())
	}
	for _, n := range []string{"SettingsFile", "ClearHolidays", "RestoreDefaults", "Ignore"} {
		if s, err := cfg.GetText(n); err != nil || s != "" {
			t.Errorf("%s: %q %v", n, s, err)
		}
	}
	cfg.Set("RestoreDefaults", "1", noFiles, &rep)
	if s, _ := cfg.GetText("BusinessDayStart"); s != "08:00:00" {
		t.Errorf("after restore: %q", s)
	}
	names := dl.ConfigNames()
	if len(names) == 0 {
		t.Fatal("no names")
	}
	for i, n := range names {
		if n == "encoding" || n == "settingsfile" || i > 0 && names[i-1] >= n {
			t.Errorf("names not sorted or not filtered at %q", n)
		}
	}
}

func TestReadFromDisk(t *testing.T) {
	dir := t.TempDir()
	p := filepath.Join(dir, "x.conf")
	if err := os.WriteFile(p, []byte("a = b\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if s, err := dl.ReadFromDisk(p); err != nil || s != "a = b\n" {
		t.Errorf("read: %q %v", s, err)
	}
	if _, err := dl.ReadFromDisk(dir); !errors.Is(err, dl.FileMissing) {
		t.Errorf("folder: %v", err)
	}
	if _, err := dl.ReadFromDisk(filepath.Join(dir, "none")); !errors.Is(err, dl.FileMissing) {
		t.Errorf("missing: %v", err)
	}
}

// TestConfigInvalidInput: one invalid input for each new public function of config.
func TestConfigInvalidInput(t *testing.T) {
	if _, err := dl.ReadFromDisk(""); !errors.Is(err, dl.FileMissing) {
		t.Errorf("ReadFromDisk empty path: %v", err)
	}
	cfg := dl.NewConfig(dl.NewContext())
	var rep dl.Report
	cfg.Set("", "x", noFiles, &rep)
	if !hasCode(rep, "unknown-setting") {
		t.Errorf("Set empty name: %v", rep.Diagnostics)
	}
	rep = dl.Report{}
	cfg.LoadText("=\nbroken", noFiles, &rep)
	if rep.InvalidLine == nil || strings.TrimSpace(*rep.InvalidLine) != "broken" {
		t.Errorf("LoadText: %+v", rep)
	}
	if _, err := cfg.GetText("nope"); !errors.Is(err, &dl.Error{Kind: dl.KindSetUnknownOption}) {
		t.Errorf("GetText: %v", err)
	}
	if _, err := cfg.GetTyped("nope"); !errors.Is(err, &dl.Error{Kind: dl.KindSetUnknownOption}) {
		t.Errorf("GetTyped: %v", err)
	}
	cfg.Set("RepeatSearchLimit", "-", noFiles, &rep)
	if cfg.SearchLimit() != 100 {
		t.Errorf("SearchLimit of no number: %d", cfg.SearchLimit())
	}
	cfg.SetZoneService(false)
	rep = dl.Report{}
	cfg.Set("TZ", "UTC", noFiles, &rep)
	if !hasCode(rep, "needs-zone-service") {
		t.Errorf("SetZoneService(false): %v", rep.Diagnostics)
	}
	if dl.FileMissing.Error() == dl.FileUnreadable.Error() {
		t.Error("FileError texts are equal")
	}
}
