package datelogic

import (
	"fmt"
	"strconv"
	"strings"
	"unicode"
)

// ShortYearKind tells how a [ShortYearRule] reads a two-digit year.
type ShortYearKind uint8

// The kinds of short-year rule.
const (
	// ShortYearRuleWindow: a window that starts N years before this year (0 to 99).
	ShortYearRuleWindow ShortYearKind = iota
	// ShortYearRulePresentCentury: the present century (setting text "C").
	ShortYearRulePresentCentury
	// ShortYearRuleCentury: the century with N hundreds (setting text "Cnn").
	ShortYearRuleCentury
	// ShortYearRuleStartYear: the hundred years that start in year N (setting text "Cnnnn").
	ShortYearRuleStartYear
)

// ShortYearRule is the rule for a two-digit year.
type ShortYearRule struct {
	Kind ShortYearKind
	N    uint16
}

// OmittedTime is the time of a date text without a time.
type OmittedTime uint8

// The values of OmittedTime.
const (
	// OmittedMidnight is 00:00:00.
	OmittedMidnight OmittedTime = iota
	// OmittedCurrent is the current time of the clock.
	OmittedCurrent
)

// RepeatRange is the default range of a recurrence.
type RepeatRange uint8

// The values of RepeatRange.
const (
	RepeatNone RepeatRange = iota
	RepeatYear
	RepeatMonth
	RepeatWeek
	RepeatDay
	RepeatAll
)

// SerializedForm is the form of the stored date text.
type SerializedForm uint8

// The values of SerializedForm.
const (
	// SerializedCompact is YYYYMMDDHH:MM:SS.
	SerializedCompact SerializedForm = iota
	// SerializedDigits is YYYYMMDDHHMMSS.
	SerializedDigits
	// SerializedDashed is YYYY-MM-DD-HH:MM:SS.
	SerializedDashed
)

// TimeOfDay is a time in the working hours. Hour is 0 to 24; 24 only with minute and second 0.
type TimeOfDay struct{ Hour, Minute, Second uint8 }

// DstMode is the preference or condition for a time in a clock setting.
type DstMode uint8

// The values of DstMode.
const (
	DstStd DstMode = iota
	DstDst
	DstStdOnly
	DstDstOnly
)

// ClockSetting is a clock instant: civil date and time, and an optional preference and zone.
type ClockSetting struct {
	// Fields are year, month, day, hour, minute, second.
	Fields [6]int32
	// Dst is the preference, or nil.
	Dst *DstMode
	// Zone is the zone name, or "" when none is given. It is not checked here.
	Zone string
}

// ClockKind tells what the "now" of a context is.
type ClockKind uint8

// The kinds of clock.
const (
	// ClockSystem: the caller reads the system clock. No setting.
	ClockSystem ClockKind = iota
	// ClockFixed: "now" is Setting and does not move.
	ClockFixed
	// ClockRunning: "now" starts at Setting and moves.
	ClockRunning
	// ClockRunningNow: "now" is the system time read in zone Zone1.
	ClockRunningNow
	// ClockRunningZones: the system time of zone Zone1 shown in zone Zone2.
	ClockRunningZones
)

// Clock is what the "now" of a [Context] is.
type Clock struct {
	Kind         ClockKind
	Setting      ClockSetting
	Zone1, Zone2 string
}

// OutcomeKind tells how an accepted setting change ended.
type OutcomeKind uint8

// The kinds of outcome.
const (
	// OutcomeStored: the value is stored.
	OutcomeStored OutcomeKind = iota
	// OutcomeDeprecated: the value is stored and the diagnostic deprecated-setting applies.
	OutcomeDeprecated
	// OutcomeFileRequested: the caller must read the configuration file named in File.
	OutcomeFileRequested
)

// Outcome is the result of a setting change that was accepted.
type Outcome struct {
	Kind OutcomeKind
	File string
}

// Named is a date text and a name: a holiday or an event.
type Named struct{ Date, Name string }

// SettingNames lists all setting names that hold a value, in lower case and sorted.
var SettingNames = []string{
	"businessdayallhours", "businessdayend", "businessdaystart", "businessweekend",
	"businessweekstart", "clearevents", "clearholidays", "encoding", "firstweekday", "fixedclock",
	"januaryfirstrule", "language", "monthyearorder", "nearestpreferslater", "numericdateorder",
	"omittedtime", "periodtimeseparator", "posixdirectives", "repeatrange", "repeatsearchlimit",
	"restoredefaults", "runningclock", "serializedform", "settingsfile", "shortyearrule", "tz",
	"weekonerule",
}

// Context holds every setting. Make it with [NewContext] or [NewFixedContext]. A plain Go copy
// shares the holiday and event lists: use [Context.Clone] for an independent copy.
type Context struct {
	language     string
	encoding     string
	hasEncoding  bool
	usOrder      bool
	monthYear    int8 // -1 none, 1 first, 0 last
	shortYear    ShortYearRule
	omitted      OmittedTime
	periodSep    bool
	firstWeekday uint8
	weekOne      WeekOneRule
	businessWeek [2]uint8
	businessDay  [2]TimeOfDay
	allHours     bool
	nearestLater bool
	holidays     []Named
	events       []Named
	repeat       RepeatRange
	searchLimit  uint32
	serialized   SerializedForm
	posix        bool
	clock        Clock
	zone         string
	hasZone      bool
}

func badValue() error { return fail(KindSetInvalidArguments, "value") }

func asciiLower(s string) string {
	b := []byte(s)
	for i, c := range b {
		if c >= 'A' && c <= 'Z' {
			b[i] = c + 32
		}
	}
	return string(b)
}

func settingFlag(v string) (bool, error) {
	switch strings.TrimSpace(v) {
	case "0":
		return false, nil
	case "1":
		return true, nil
	}
	return false, badValue()
}

// settingDigits reads 1 to 9 ASCII digits.
func settingDigits(v string) (uint32, bool) {
	if v == "" || len(v) > 9 {
		return 0, false
	}
	for i := 0; i < len(v); i++ {
		if v[i] < '0' || v[i] > '9' {
			return 0, false
		}
	}
	n, err := strconv.ParseUint(v, 10, 32)
	return uint32(n), err == nil
}

func settingWeekday(v string) (uint8, error) {
	if n, ok := settingDigits(strings.TrimSpace(v)); ok && n >= 1 && n <= 7 {
		return uint8(n), nil
	}
	return 0, badValue()
}

// timeOfDaySetting reads H:MM, HH:MM or HH:MM:SS; 24:00:00 is the largest.
func timeOfDaySetting(v string) (TimeOfDay, error) {
	parts := strings.Split(strings.TrimSpace(v), ":")
	if len(parts) < 2 || len(parts) > 3 {
		return TimeOfDay{}, badValue()
	}
	var n [3]uint32
	for i, p := range parts {
		if len(p) > 2 {
			return TimeOfDay{}, badValue()
		}
		d, ok := settingDigits(p)
		if !ok {
			return TimeOfDay{}, badValue()
		}
		n[i] = d
	}
	if n[1] > 59 || n[2] > 59 || n[0] > 24 || (n[0] == 24 && (n[1] > 0 || n[2] > 0)) {
		return TimeOfDay{}, badValue()
	}
	return TimeOfDay{uint8(n[0]), uint8(n[1]), uint8(n[2])}, nil
}

func shortYearSetting(v string) (ShortYearRule, error) {
	v = strings.TrimSpace(v)
	if len(v) > 0 && (v[0] == 'C' || v[0] == 'c') {
		rest := v[1:]
		switch len(rest) {
		case 0:
			return ShortYearRule{Kind: ShortYearRulePresentCentury}, nil
		case 2, 4:
			n, ok := settingDigits(rest)
			if !ok {
				return ShortYearRule{}, badValue()
			}
			if len(rest) == 2 {
				return ShortYearRule{Kind: ShortYearRuleCentury, N: uint16(n)}, nil
			}
			return ShortYearRule{Kind: ShortYearRuleStartYear, N: uint16(n)}, nil
		}
		return ShortYearRule{}, badValue()
	}
	if n, ok := settingDigits(v); ok && n <= 99 && len(v) <= 2 {
		return ShortYearRule{Kind: ShortYearRuleWindow, N: uint16(n)}, nil
	}
	return ShortYearRule{}, badValue()
}

func weekOneSetting(v string) (WeekOneRule, error) {
	r, err := WeekOneRuleParse(strings.TrimSpace(v))
	if err != nil {
		return WeekOneRule{}, badValue()
	}
	return r, nil
}

func daysInMonthSetting(y, m int32) int32 {
	switch {
	case m == 2 && ((y%4 == 0 && y%100 != 0) || y%400 == 0):
		return 29
	case m == 2:
		return 28
	case m == 4 || m == 6 || m == 9 || m == 11:
		return 30
	}
	return 31
}

func zoneText(v string) (string, error) {
	v = strings.TrimSpace(v)
	if v == "" || strings.ContainsRune(v, ',') || strings.IndexFunc(v, unicode.IsControl) >= 0 {
		return "", badValue()
	}
	return v, nil
}

// clockDate reads YYYY-MM-DD[ HH:MM[:SS]] (also with T) and the stored forms of a date.
func clockDate(v string) ([6]int32, error) {
	v = strings.TrimSpace(v)
	if len(v) >= 11 && v[10] == '-' && v[4] == '-' {
		v = v[:10] + " " + v[11:]
	} else if len(v) >= 10 && allDigits(v[:8]) {
		v = v[:4] + "-" + v[4:6] + "-" + v[6:8] + " " + v[8:]
	}
	d, t, hasT := v, "", false
	if i := strings.IndexAny(v, " T"); i >= 0 {
		d, t, hasT = v[:i], strings.TrimSpace(v[i+1:]), true
	}
	dp := strings.Split(d, "-")
	if len(dp) != 3 || len(dp[0]) != 4 || len(dp[1]) != 2 || len(dp[2]) != 2 {
		return [6]int32{}, badValue()
	}
	var n [3]uint32
	for i := range dp {
		x, ok := settingDigits(dp[i])
		if !ok {
			return [6]int32{}, badValue()
		}
		n[i] = x
	}
	y, m, day := int32(n[0]), int32(n[1]), int32(n[2])
	if m < 1 || m > 12 || day < 1 || day > daysInMonthSetting(y, m) || y < 1 {
		return [6]int32{}, badValue()
	}
	var tod TimeOfDay
	if hasT {
		var err error
		if tod, err = timeOfDaySetting(t); err != nil {
			return [6]int32{}, err
		}
	}
	if tod.Hour == 24 {
		return [6]int32{}, badValue()
	}
	return [6]int32{y, m, day, int32(tod.Hour), int32(tod.Minute), int32(tod.Second)}, nil
}

func clockSettingText(v string) (ClockSetting, error) {
	parts := strings.Split(v, ",")
	if len(parts) > 3 {
		return ClockSetting{}, badValue()
	}
	fields, err := clockDate(parts[0])
	if err != nil {
		return ClockSetting{}, err
	}
	cs := ClockSetting{Fields: fields}
	for _, p := range parts[1:] {
		var m *DstMode
		for name, mode := range map[string]DstMode{"std": DstStd, "dst": DstDst, "stdonly": DstStdOnly, "dstonly": DstDstOnly} {
			if asciiLower(strings.TrimSpace(p)) == name {
				mode := mode
				m = &mode
			}
		}
		switch {
		case m != nil && cs.Dst == nil && cs.Zone == "":
			cs.Dst = m
		case m != nil:
			return ClockSetting{}, badValue()
		case cs.Zone == "":
			z, err := zoneText(p)
			if err != nil {
				return ClockSetting{}, err
			}
			cs.Zone = z
		default:
			return ClockSetting{}, badValue()
		}
	}
	return cs, nil
}

func runningClockText(v string) (Clock, error) {
	parts := strings.Split(v, ",")
	p0 := asciiLower(strings.TrimSpace(parts[0]))
	if len(parts) == 3 && (p0 == "now" || p0 == "zone") {
		if p1 := asciiLower(strings.TrimSpace(parts[1])); p1 == "std" || p1 == "dst" {
			parts = []string{parts[0], parts[2]}
		}
	}
	if len(parts) == 2 && p0 == "now" {
		z, err := zoneText(parts[1])
		if err != nil {
			return Clock{}, err
		}
		return Clock{Kind: ClockRunningNow, Zone1: z}, nil
	}
	if len(parts) == 2 && strings.TrimSpace(parts[0]) != "" {
		if _, err := clockDate(parts[0]); err != nil {
			a, err := zoneText(parts[0])
			if err != nil {
				return Clock{}, err
			}
			b, err := zoneText(parts[1])
			if err != nil {
				return Clock{}, err
			}
			return Clock{Kind: ClockRunningZones, Zone1: a, Zone2: b}, nil
		}
	}
	cs, err := clockSettingText(v)
	if err != nil {
		return Clock{}, err
	}
	return Clock{Kind: ClockRunning, Setting: cs}, nil
}

// NewContext gives a context with the defaults of section 1.5 of the protocol.
func NewContext() *Context {
	return &Context{
		language: "English", usOrder: true, monthYear: -1,
		shortYear: ShortYearRule{Kind: ShortYearRuleWindow, N: 89}, firstWeekday: 1,
		weekOne: WeekOneRule{Kind: WeekOneJanuary, N: 4}, businessWeek: [2]uint8{1, 5},
		businessDay:  [2]TimeOfDay{{8, 0, 0}, {17, 0, 0}},
		nearestLater: true, searchLimit: 100,
	}
}

// NewFixedContext gives the fixed context of section 1.4: Etc/UTC, fixed clock
// 2040-02-28 10:20:30, working day from 09:00 to 17:00.
func NewFixedContext() *Context {
	c := NewContext()
	c.zone, c.hasZone = "Etc/UTC", true
	c.clock = Clock{Kind: ClockFixed, Setting: ClockSetting{Fields: [6]int32{2040, 2, 28, 10, 20, 30}}}
	c.businessDay[0] = TimeOfDay{9, 0, 0}
	return c
}

// Clone gives an independent copy: a change in the copy never changes the original.
func (c *Context) Clone() *Context {
	n := *c
	n.holidays = append([]Named(nil), c.holidays...)
	n.events = append([]Named(nil), c.events...)
	return &n
}

// Set sets a setting by name (letter case ignored). On an error nothing changes. It fails with
// KindSetUnknownOption (argument "name") for an unknown name and KindSetInvalidArguments
// (argument "value") for a value that the setting does not permit.
func (c *Context) Set(name, value string) (Outcome, error) {
	key := asciiLower(strings.TrimSpace(name))
	next := *c
	outcome := Outcome{Kind: OutcomeStored}
	var err error
	switch key {
	case "restoredefaults":
		*c = *NewContext()
		return outcome, nil
	case "settingsfile":
		p := strings.TrimSpace(value)
		if p == "" || strings.ContainsRune(p, 0) {
			return Outcome{}, badValue()
		}
		return Outcome{Kind: OutcomeFileRequested, File: p}, nil
	case "language":
		v := strings.TrimSpace(value)
		if v == "" || strings.IndexFunc(v, unicode.IsControl) >= 0 {
			return Outcome{}, badValue()
		}
		next.language = v
	case "encoding":
		v := strings.TrimSpace(value)
		if v == "" || strings.Count(v, ",") > 1 || strings.IndexFunc(v, unicode.IsControl) >= 0 {
			return Outcome{}, badValue()
		}
		next.encoding, next.hasEncoding = v, true
	case "numericdateorder":
		v := strings.TrimSpace(value)
		if v == "" {
			return Outcome{}, badValue()
		}
		next.usOrder = asciiLower(v) == "us"
	case "monthyearorder":
		switch asciiLower(strings.TrimSpace(value)) {
		case "":
			next.monthYear = -1
		case "first":
			next.monthYear = 1
		case "last":
			next.monthYear = 0
		default:
			return Outcome{}, badValue()
		}
	case "shortyearrule":
		next.shortYear, err = shortYearSetting(value)
	case "omittedtime":
		switch asciiLower(strings.TrimSpace(value)) {
		case "midnight":
			next.omitted = OmittedMidnight
		case "curr":
			next.omitted = OmittedCurrent
		default:
			return Outcome{}, badValue()
		}
	case "periodtimeseparator":
		next.periodSep, err = settingFlag(value)
	case "firstweekday":
		next.firstWeekday, err = settingWeekday(value)
	case "weekonerule":
		next.weekOne, err = weekOneSetting(value)
	case "januaryfirstrule":
		var on bool
		if on, err = settingFlag(value); err == nil {
			next.weekOne = WeekOneRule{Kind: WeekOneJanuary, N: 4}
			if on {
				next.weekOne.N = 1
			}
			outcome.Kind = OutcomeDeprecated
		}
	case "businessweekstart":
		next.businessWeek[0], err = settingWeekday(value)
	case "businessweekend":
		next.businessWeek[1], err = settingWeekday(value)
	case "businessdaystart":
		next.businessDay[0], err = timeOfDaySetting(value)
	case "businessdayend":
		next.businessDay[1], err = timeOfDaySetting(value)
	case "businessdayallhours":
		next.allHours, err = settingFlag(value)
	case "nearestpreferslater":
		next.nearestLater, err = settingFlag(value)
	case "clearholidays":
		next.holidays = nil
	case "clearevents":
		next.events = nil
	case "repeatrange":
		modes := map[string]RepeatRange{"none": RepeatNone, "year": RepeatYear, "month": RepeatMonth, "week": RepeatWeek, "day": RepeatDay, "all": RepeatAll}
		m, ok := modes[asciiLower(strings.TrimSpace(value))]
		if !ok {
			return Outcome{}, badValue()
		}
		next.repeat = m
	case "repeatsearchlimit":
		n, ok := settingDigits(strings.TrimSpace(value))
		if !ok {
			return Outcome{}, badValue()
		}
		next.searchLimit = n
	case "serializedform":
		switch strings.TrimSpace(value) {
		case "0":
			next.serialized = SerializedCompact
		case "1":
			next.serialized = SerializedDigits
		case "2":
			next.serialized = SerializedDashed
		default:
			return Outcome{}, badValue()
		}
	case "posixdirectives":
		next.posix, err = settingFlag(value)
	case "fixedclock":
		var cs ClockSetting
		if cs, err = clockSettingText(value); err == nil {
			next.clock = Clock{Kind: ClockFixed, Setting: cs}
		}
	case "runningclock":
		next.clock, err = runningClockText(value)
	case "tz":
		next.zone, err = zoneText(value)
		next.hasZone = err == nil
	default:
		return Outcome{}, fail(KindSetUnknownOption, "name")
	}
	if err != nil {
		return Outcome{}, err
	}
	*c = next
	return outcome, nil
}

// KeepClock sets the clock as it was (used when the settings go back to their defaults).
func (c *Context) KeepClock(clock Clock) { c.clock = clock }

// UseSystemClock goes back to the system clock (no fixed or running clock).
func (c *Context) UseSystemClock() { c.clock = Clock{Kind: ClockSystem} }

// AddHoliday adds a holiday (date text and name). The date is not checked here.
func (c *Context) AddHoliday(date, name string) { c.holidays = append(c.holidays, Named{date, name}) }

// AddEvent adds an event (date text and name). The date is not checked here.
func (c *Context) AddEvent(date, name string) { c.events = append(c.events, Named{date, name}) }

// Holidays gives a copy of the holidays, in the order added.
func (c *Context) Holidays() []Named { return append([]Named(nil), c.holidays...) }

// Events gives a copy of the events, in the order added.
func (c *Context) Events() []Named { return append([]Named(nil), c.events...) }

// Get reads a setting as text, by name (letter case ignored). The name of a setting that only
// acts (RestoreDefaults, SettingsFile, Clear*, JanuaryFirstRule) fails with KindSetUnknownOption
// (argument "name"). An unset value gives an empty text.
func (c *Context) Get(name string) (string, error) {
	tod := func(t TimeOfDay) string { return fmt.Sprintf("%02d:%02d:%02d", t.Hour, t.Minute, t.Second) }
	b := func(v bool) string {
		if v {
			return "1"
		}
		return "0"
	}
	switch asciiLower(strings.TrimSpace(name)) {
	case "language":
		return c.language, nil
	case "encoding":
		return c.encoding, nil
	case "numericdateorder":
		if c.usOrder {
			return "US", nil
		}
		return "other", nil
	case "monthyearorder":
		return [...]string{"last", "first", ""}[map[int8]int{0: 0, 1: 1, -1: 2}[c.monthYear]], nil
	case "shortyearrule":
		switch c.shortYear.Kind {
		case ShortYearRuleWindow:
			return strconv.Itoa(int(c.shortYear.N)), nil
		case ShortYearRulePresentCentury:
			return "C", nil
		case ShortYearRuleCentury:
			return fmt.Sprintf("C%02d", c.shortYear.N), nil
		}
		return fmt.Sprintf("C%04d", c.shortYear.N), nil
	case "omittedtime":
		return [...]string{"midnight", "curr"}[c.omitted], nil
	case "periodtimeseparator":
		return b(c.periodSep), nil
	case "firstweekday":
		return strconv.Itoa(int(c.firstWeekday)), nil
	case "weekonerule":
		switch c.weekOne.Kind {
		case WeekOneJanuary:
			return fmt.Sprintf("jan%d", c.weekOne.N), nil
		case WeekOneWeekday:
			return fmt.Sprintf("dow%d", c.weekOne.N), nil
		}
		return "firstweekday", nil
	case "businessweekstart":
		return strconv.Itoa(int(c.businessWeek[0])), nil
	case "businessweekend":
		return strconv.Itoa(int(c.businessWeek[1])), nil
	case "businessdaystart":
		return tod(c.businessDay[0]), nil
	case "businessdayend":
		return tod(c.businessDay[1]), nil
	case "businessdayallhours":
		return b(c.allHours), nil
	case "nearestpreferslater":
		return b(c.nearestLater), nil
	case "repeatrange":
		return [...]string{"none", "year", "month", "week", "day", "all"}[c.repeat], nil
	case "repeatsearchlimit":
		return strconv.FormatUint(uint64(c.searchLimit), 10), nil
	case "serializedform":
		return [...]string{"0", "1", "2"}[c.serialized], nil
	case "posixdirectives":
		return b(c.posix), nil
	case "tz":
		return c.zone, nil
	}
	return "", fail(KindSetUnknownOption, "name")
}

// Clock gives the clock of the context.
func (c *Context) Clock() Clock { return c.clock }

// Zone gives the zone of the context and whether one is set.
func (c *Context) Zone() (string, bool) { return c.zone, c.hasZone }

// BusinessWeek gives the first and the last day of the work week, 1 (Monday) to 7 (Sunday).
func (c *Context) BusinessWeek() (uint8, uint8) { return c.businessWeek[0], c.businessWeek[1] }

// BusinessDay gives the start and the end of the working day.
func (c *Context) BusinessDay() (TimeOfDay, TimeOfDay) { return c.businessDay[0], c.businessDay[1] }

// AllHours tells whether every hour of a working day is a working hour.
func (c *Context) AllHours() bool { return c.allHours }

// NearestPrefersLater tells whether the nearest working day looks at the later day first in a tie.
func (c *Context) NearestPrefersLater() bool { return c.nearestLater }

// FirstWeekday gives the first weekday, 1 (Monday) to 7 (Sunday).
func (c *Context) FirstWeekday() uint8 { return c.firstWeekday }

// WeekOneRule gives the rule for week one.
func (c *Context) WeekOneRule() WeekOneRule { return c.weekOne }

// UsOrder tells whether 1/2/2040 reads month first (NumericDateOrder is US).
func (c *Context) UsOrder() bool { return c.usOrder }

// MonthYearOrder tells how to read a month with a four-digit number: ok false is not allowed;
// first true is the first day of the month, false the last moment of the month.
func (c *Context) MonthYearOrder() (first, ok bool) { return c.monthYear == 1, c.monthYear >= 0 }

// ShortYearRule gives the rule for a two-digit year.
func (c *Context) ShortYearRule() ShortYearRule { return c.shortYear }
