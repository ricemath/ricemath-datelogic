package datelogic

import (
	"errors"
	"os"
	"sort"
	"strconv"
	"strings"
	"time"
	// The zone data of the Go standard library, so the period of a wall time is known without
	// a system zone folder.
	_ "time/tzdata"
)

// FileError tells why a configuration file could not be read.
type FileError uint8

// The reasons of FileError.
const (
	// FileMissing: there is no such file, or it is not a file.
	FileMissing FileError = iota + 1
	// FileUnreadable: the file exists and cannot be read.
	FileUnreadable
)

// Error gives the reason as text.
func (e FileError) Error() string {
	if e == FileMissing {
		return "file missing"
	}
	return "file unreadable"
}

// Reader gives the text of a file by its path. It returns FileMissing or FileUnreadable.
type Reader func(path string) (string, error)

// ReadFromDisk is the reader of the working folder.
func ReadFromDisk(path string) (string, error) {
	st, err := os.Stat(path)
	if err != nil || !st.Mode().IsRegular() {
		return "", FileMissing
	}
	b, err := os.ReadFile(path)
	if err != nil {
		return "", FileUnreadable
	}
	return string(b), nil
}

// Value is a setting as the interfaces show it: a text, or a number when IsNumber is true.
type Value struct {
	Text     string
	Number   int64
	IsNumber bool
}

// Report holds the diagnostics of one request, and the invalid line that stopped a file.
type Report struct {
	// Diagnostics are the diagnostic codes, in the order found.
	Diagnostics []string
	// InvalidLine is the text of the first invalid line (loading stops there), or nil.
	InvalidLine *string
}

const maxConfigDepth = 16

type configPair struct{ key, value string }

// Config is a context with the texts that the settings show, and the diagnostics of one setting
// at a time. Make it with [NewConfig].
type Config struct {
	ctx           *Context
	orderText     string
	languageText  string
	languageNamed bool
	encodingText  string
	limitText     string
	rangeText     string
	allHoursText  string
	hasAllHours   bool
	explicit      []string
	raw           []configPair
	zoneService   bool
}

func ctxText(c *Context, name string) string {
	s, _ := c.Get(name)
	return s
}

// NewConfig makes a configuration over a context. The configuration owns the context.
func NewConfig(ctx *Context) *Config {
	return &Config{
		ctx:          ctx,
		orderText:    ctxText(ctx, "numericdateorder"),
		languageText: ctxText(ctx, "language"),
		encodingText: ctxText(ctx, "encoding"),
		limitText:    ctxText(ctx, "repeatsearchlimit"),
		rangeText:    ctxText(ctx, "repeatrange"),
		zoneService:  true,
	}
}

func configTime(v string) (string, bool) {
	v = strings.TrimSpace(v)
	if strings.Contains(v, ":") {
		return v, true
	}
	if v == "" || strings.IndexFunc(v, func(r rune) bool { return r < '0' || r > '9' }) >= 0 {
		return "", false
	}
	switch len(v) {
	case 1:
		return "0" + v + ":00:00", true
	case 2:
		return v + ":00:00", true
	case 4:
		return v[0:2] + ":" + v[2:4] + ":00", true
	case 6:
		return v[0:2] + ":" + v[2:4] + ":" + v[4:6], true
	}
	return "", false
}

func secondsOf(t TimeOfDay) uint32 {
	return uint32(t.Hour)*3600 + uint32(t.Minute)*60 + uint32(t.Second)
}

func languageKnown(name string) bool {
	lower := strings.ToLower(strings.TrimSpace(name))
	switch lower {
	case "en":
		lower = "english"
	case "fr":
		lower = "french"
	case "de":
		lower = "german"
	case "es":
		lower = "spanish"
	case "nl":
		lower = "dutch"
	case "sv":
		lower = "swedish"
	}
	_, err := NewWordTable(lower)
	return err == nil
}

func zoneKnown(name string) bool {
	_, err := CanonicalZone(strings.TrimSpace(name))
	return err == nil
}

type zonePeriod struct {
	wallStart, wallEnd int64
	isDST              bool
}

// periodAtWall finds the period of a zone that holds a local time. Where two periods hold it
// (a repeated time) the one with the preferred daylight flag wins, else the later one.
func periodAtWall(zone string, wall int64, preferDST bool) (zonePeriod, bool) {
	canon, err := CanonicalZone(strings.TrimSpace(zone))
	if err != nil {
		return zonePeriod{}, false
	}
	loc, err := time.LoadLocation(canon)
	if err != nil {
		return zonePeriod{}, false
	}
	const window = 2 * 86400
	const far = int64(1) << 60
	t := time.Unix(wall-window, 0).In(loc)
	last := wall + window
	var found []zonePeriod
	for {
		_, off := t.Zone()
		start, end := t.ZoneBounds()
		us, ue := -far, far
		if !start.IsZero() {
			us = start.Unix()
		}
		if !end.IsZero() {
			ue = end.Unix() - 1
		}
		p := zonePeriod{us + int64(off), ue + int64(off), t.IsDST()}
		if us == -far {
			p.wallStart = -far
		}
		if ue == far {
			p.wallEnd = far
		}
		if p.wallStart <= wall && wall <= p.wallEnd {
			found = append(found, p)
		}
		if end.IsZero() || end.Unix() > last {
			break
		}
		t = end
	}
	if len(found) == 0 {
		return zonePeriod{}, false
	}
	for _, p := range found {
		if p.isDST == preferDST {
			return p, true
		}
	}
	return found[len(found)-1], true
}

func epochOfFields(f [6]int32) (int64, bool) {
	y, mo, d, h, mi, s := int64(f[0]), int64(f[1]), int64(f[2]), int64(f[3]), int64(f[4]), int64(f[5])
	if y < -100000 || y > 100000 || mo < 1 || mo > 12 {
		return 0, false
	}
	if d < 1 || d > int64(daysInMonthSetting(f[0], f[1])) || h < 0 || h > 23 || mi < 0 || mi > 59 || s < 0 || s > 59 {
		return 0, false
	}
	return time.Date(int(y), time.Month(mo), int(d), int(h), int(mi), int(s), 0, time.UTC).Unix(), true
}

// SetZoneService says whether the configuration has a zone service. Without one, the settings
// FixedClock, RunningClock and TZ give the diagnostic needs-zone-service and change nothing.
func (c *Config) SetZoneService(available bool) { c.zoneService = available }

// ConfigNames gives the names of all settings, sorted. Encoding and SettingsFile are not in it.
func ConfigNames() []string {
	var names []string
	for _, n := range SettingNames {
		if n != "encoding" && n != "settingsfile" {
			names = append(names, n)
		}
	}
	sort.Strings(names)
	return names
}

// Context gives the context with the settings.
func (c *Config) Context() *Context { return c.ctx }

func (c *Config) checkClock(s ClockSetting) bool {
	zone := s.Zone
	if zone == "" {
		zone = "Etc/UTC"
	}
	if !zoneKnown(zone) {
		return false
	}
	wall, ok := epochOfFields(s.Fields)
	if !ok {
		return false
	}
	prefer := s.Dst != nil && (*s.Dst == DstDst || *s.Dst == DstDstOnly)
	p, ok := periodAtWall(zone, wall, prefer)
	if !ok {
		return false
	}
	if s.Dst != nil {
		switch *s.Dst {
		case DstStdOnly:
			return !p.isDST
		case DstDstOnly:
			return p.isDST
		}
	}
	return true
}

func (c *Config) remember(key, value string) {
	kept := c.raw[:0]
	for _, p := range c.raw {
		if p.key != key {
			kept = append(kept, p)
		}
	}
	c.raw = append(kept, configPair{key, value})
}

func (r *Report) add(code string) { r.Diagnostics = append(r.Diagnostics, code) }

// Set applies one setting. The diagnostics go to the report. A setting that is not accepted
// changes nothing.
func (c *Config) Set(name, value string, reader Reader, report *Report) {
	c.setAt(name, value, reader, report, 0)
}

func (c *Config) setAt(name, value string, reader Reader, report *Report, depth int) {
	key := asciiLower(strings.TrimSpace(name))
	if !c.zoneService && (key == "fixedclock" || key == "runningclock" || key == "tz") {
		report.add("needs-zone-service")
		return
	}
	switch key {
	case "ignore":
	case "restoredefaults":
		zs, clock := c.zoneService, c.ctx.Clock()
		*c = *NewConfig(NewContext())
		c.zoneService = zs
		c.ctx.KeepClock(clock)
		c.languageText = "english"
	case "settingsfile":
		path := strings.TrimSpace(value)
		if path == "" {
			return
		}
		if depth >= maxConfigDepth {
			report.add("missing-file")
			return
		}
		text, err := reader(path)
		switch {
		case err == nil:
			c.loadAt(text, reader, report, depth+1)
		case errors.Is(err, FileMissing):
			report.add("missing-file")
		default:
			report.add("unreadable-file")
		}
	case "numericdateorder":
		v := strings.TrimSpace(value)
		if v == "US" {
			_, _ = c.ctx.Set("numericdateorder", "US")
		} else {
			_, _ = c.ctx.Set("numericdateorder", "other")
		}
		c.orderText = v
	case "language":
		v := strings.TrimSpace(value)
		if languageKnown(v) {
			if _, err := c.ctx.Set("language", v); err == nil {
				c.languageText, c.languageNamed = v, true
				return
			}
		}
		report.add("invalid-language")
	case "encoding":
		v := strings.TrimSpace(value)
		parts := strings.Split(v, ",")
		ok := len(parts) <= 2
		for _, p := range parts {
			p = strings.TrimSpace(p)
			ok = ok && (p == "" || EncodingIsKnown(p))
		}
		if ok {
			c.encodingText = v
		} else {
			report.add("invalid-setting")
		}
	case "serializedform":
		v := strings.TrimSpace(value)
		if v == "0" || v == "1" || v == "2" {
			_, _ = c.ctx.Set("serializedform", v)
		} else {
			report.add("invalid-value")
		}
	case "repeatsearchlimit":
		v := strings.TrimSpace(value)
		_, _ = c.ctx.Set("repeatsearchlimit", v)
		c.limitText = v
	case "repeatrange":
		v := strings.TrimSpace(value)
		lower := asciiLower(v)
		if _, err := c.ctx.Set("repeatrange", lower); err != nil {
			report.add("invalid-setting")
			return
		}
		if lower != v {
			_, _ = c.ctx.Set("repeatrange", "none")
		}
		c.rangeText = v
	case "januaryfirstrule":
		if _, err := c.ctx.Set(key, value); err != nil {
			report.add("invalid-setting")
		} else {
			report.add("deprecated-setting")
		}
	case "tz":
		switch {
		case !zoneKnown(value):
			report.add("invalid-zone")
		default:
			if _, err := c.ctx.Set("tz", value); err == nil {
				report.add("deprecated-setting")
			} else {
				report.add("invalid-setting")
			}
		}
	case "fixedclock", "runningclock":
		if key == "fixedclock" && strings.EqualFold(strings.TrimSpace(value), "now") {
			c.ctx.UseSystemClock()
			return
		}
		next := c.ctx.Clone()
		if _, err := next.Set(key, value); err != nil {
			report.add("invalid-setting")
			return
		}
		ok := true
		clock := next.Clock()
		switch clock.Kind {
		case ClockFixed, ClockRunning:
			ok = c.checkClock(clock.Setting)
		case ClockRunningNow:
			ok = zoneKnown(clock.Zone1)
		case ClockRunningZones:
			ok = (clock.Zone1 == "zone" || zoneKnown(clock.Zone1)) && zoneKnown(clock.Zone2)
		}
		if ok {
			c.ctx = next
		} else {
			report.add("invalid-zone")
		}
	case "businessweekstart", "businessweekend":
		v := strings.TrimLeft(strings.TrimSpace(value), "+")
		next := c.ctx.Clone()
		if _, err := next.Set(key, v); err != nil {
			report.add("invalid-setting")
			return
		}
		s, e := next.BusinessWeek()
		if s >= e {
			report.add("invalid-setting")
			return
		}
		c.ctx = next
		c.remember(key, strings.TrimSpace(value))
		c.explicit = append(c.explicit, key)
	case "businessdaystart", "businessdayend":
		t, ok := configTime(value)
		if !ok {
			report.add("invalid-setting")
			return
		}
		next := c.ctx.Clone()
		if _, err := next.Set(key, t); err != nil {
			report.add("invalid-setting")
			return
		}
		s, e := next.BusinessDay()
		if secondsOf(s) >= secondsOf(e) {
			report.add("invalid-setting")
			return
		}
		c.ctx = next
		c.hasAllHours = false
		c.allHoursText = ""
	case "businessdayallhours":
		if _, err := c.ctx.Set(key, value); err != nil {
			report.add("invalid-setting")
			return
		}
		if strings.TrimSpace(value) == "1" {
			_, _ = c.ctx.Set("businessdaystart", "00:00:00")
			_, _ = c.ctx.Set("businessdayend", "24:00:00")
		}
		c.allHoursText, c.hasAllHours = strings.TrimSpace(value), true
	default:
		out, err := c.ctx.Set(key, value)
		switch {
		case err == nil:
			_ = out // stored, deprecated or file requested: all keep the setting
			if key == "weekonerule" {
				c.remember(key, strings.TrimSpace(value))
			}
			c.explicit = append(c.explicit, key)
		case errors.Is(err, &Error{Kind: KindSetUnknownOption}):
			report.add("unknown-setting")
		default:
			report.add("invalid-setting")
		}
	}
}

// LoadText reads the text of a configuration file and applies it (sections Conf, Holidays and
// Events).
func (c *Config) LoadText(text string, reader Reader, report *Report) {
	c.loadAt(text, reader, report, 0)
}

func (c *Config) loadAt(text string, reader Reader, report *Report, depth int) {
	const (
		secConf = iota
		secHolidays
		secEvents
		secUnknown
	)
	section := secConf
	for _, raw := range splitLines(text) {
		if report.InvalidLine != nil {
			return
		}
		line := strings.TrimSpace(raw)
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if strings.HasPrefix(line, "*") {
			switch asciiLower(strings.TrimSpace(line[1:])) {
			case "conf":
				section = secConf
			case "holidays":
				section = secHolidays
			case "events":
				section = secEvents
			default:
				report.add("unknown-section")
				section = secUnknown
			}
			continue
		}
		if section == secUnknown {
			continue
		}
		i := strings.IndexByte(line, '=')
		if i < 0 {
			l := line
			report.InvalidLine = &l
			return
		}
		left, right := strings.TrimSpace(line[:i]), strings.TrimSpace(line[i+1:])
		switch section {
		case secConf:
			c.setAt(left, right, reader, report, depth)
		case secHolidays:
			c.ctx.AddHoliday(left, right)
		case secEvents:
			c.ctx.AddEvent(left, right)
		}
	}
}

// splitLines splits at \n and drops one \r before it, as a text reader does.
func splitLines(text string) []string {
	if text == "" {
		return nil
	}
	lines := strings.Split(text, "\n")
	if lines[len(lines)-1] == "" {
		lines = lines[:len(lines)-1]
	}
	for i, l := range lines {
		lines[i] = strings.TrimSuffix(l, "\r")
	}
	return lines
}

// SearchLimit gives the attempt limit: the stored text as a number; 100 when it is no number.
func (c *Config) SearchLimit() int64 {
	n, err := strconv.ParseInt(strings.TrimSpace(c.limitText), 10, 64)
	if err != nil {
		return 100
	}
	return n
}

func (c *Config) flagOf(key string) int64 {
	k := c.ctx.Clock().Kind
	running := k == ClockRunning || k == ClockRunningNow || k == ClockRunningZones
	fixed := running || k == ClockFixed
	if key == "fixedclock" {
		return b2i(fixed)
	}
	return b2i(running)
}

func b2i(b bool) int64 {
	if b {
		return 1
	}
	return 0
}

// GetText gives a setting as text, as the interfaces show it. Names that only act read as an
// empty text. It fails with KindSetUnknownOption for a name that is not a setting.
func (c *Config) GetText(name string) (string, error) {
	key := asciiLower(strings.TrimSpace(name))
	for _, p := range c.raw {
		if p.key == key {
			return p.value, nil
		}
	}
	switch key {
	case "numericdateorder":
		return c.orderText, nil
	case "language":
		return c.languageText, nil
	case "encoding":
		return c.encodingText, nil
	case "repeatsearchlimit":
		return c.limitText, nil
	case "repeatrange":
		return c.rangeText, nil
	case "businessdayallhours":
		if c.hasAllHours {
			return c.allHoursText, nil
		}
		return ctxText(c.ctx, key), nil
	case "fixedclock", "runningclock":
		return strconv.FormatInt(c.flagOf(key), 10), nil
	case "settingsfile", "clearholidays", "clearevents", "januaryfirstrule", "restoredefaults", "ignore":
		return "", nil
	}
	return c.ctx.Get(key)
}

func (c *Config) numberOf(key string) (Value, error) {
	s, err := c.GetText(key)
	if err != nil {
		return Value{}, err
	}
	n, _ := strconv.ParseInt(s, 10, 64)
	return Value{Number: n, IsNumber: true}, nil
}

// GetTyped gives a setting as a typed value: numbers for the weekdays, the clock flags and the
// 24-hour flag, texts for the others. It fails with KindSetUnknownOption for a name that is not
// a setting.
func (c *Config) GetTyped(name string) (Value, error) {
	key := asciiLower(strings.TrimSpace(name))
	explicit := false
	for _, k := range c.explicit {
		explicit = explicit || k == key
	}
	switch {
	case key == "fixedclock" || key == "runningclock":
		return Value{Number: c.flagOf(key), IsNumber: true}, nil
	case (key == "firstweekday" || key == "businessweekstart" || key == "businessweekend") && !explicit:
		return c.numberOf(key)
	case key == "businessdayallhours" && !c.hasAllHours:
		return c.numberOf(key)
	}
	s, err := c.GetText(key)
	return Value{Text: s}, err
}
