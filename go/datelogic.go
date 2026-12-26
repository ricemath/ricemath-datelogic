// Package datelogic is a pure Go port of the Rust crate ricemath-datelogic. It uses only the
// standard library.
//
// Every function that can fail gives a value and an error. The error is an [*Error]: it carries
// the [Kind] and the name of the argument, and it works with [errors.Is] and [errors.As]. No
// function stops the process on bad input.
//
// # Clock
//
// The present time is an argument. When the caller leaves it out (no [WithNow] option), the
// package takes the clock of the system (the function time.Now). A caller that gives the time
// with [WithNow] gets a result that does not depend on the clock.
package datelogic

import (
	"errors"
	"strings"
	"time"
)

// Kind is the code of an error, in the form STAGE/REASON (spec/PROTOCOL.md, section 1.6).
type Kind string

// Error is the error of a library function.
type Error struct {
	// Kind is the code of the error.
	Kind Kind
	// Arg is the name of the argument that the function rejected. It can be empty.
	Arg string
}

// Error gives the kind and the argument name.
func (e *Error) Error() string {
	if e.Arg == "" {
		return string(e.Kind)
	}
	return string(e.Kind) + " (argument " + e.Arg + ")"
}

// Is reports true when target is an *Error of the same kind. An empty Arg in target matches any
// argument name, so errors.Is(err, &Error{Kind: KindParseEmpty}) tests the kind only.
func (e *Error) Is(target error) bool {
	var t *Error
	if !errors.As(target, &t) {
		return false
	}
	return t.Kind == e.Kind && (t.Arg == "" || t.Arg == e.Arg)
}

func fail(kind Kind, arg string) error { return &Error{Kind: kind, Arg: arg} }

// Instant is a point on the UTC time line in whole seconds from 1970-01-01 00:00:00 UTC. The
// year is 1 to 9999.
type Instant struct{ seconds int64 }

const (
	minSeconds = -62135596800 // 0001-01-01 00:00:00 UTC
	maxSeconds = 253402300799 // 9999-12-31 23:59:59 UTC
	shownForm  = "2006-01-02 15:04:05"
	// UTCZone is the zone name of the shown form.
	UTCZone = "Etc/UTC"
)

// FromEpochSeconds gives the instant of epoch seconds. It fails with KindSetInvalidArguments
// when the year would be outside 1 to 9999.
func FromEpochSeconds(seconds int64) (Instant, error) {
	if seconds < minSeconds || seconds > maxSeconds {
		return Instant{}, fail(KindSetInvalidArguments, "seconds")
	}
	return Instant{seconds}, nil
}

// ParseShownUTC reads the shown form "YYYY-MM-DD HH:MM:SS Etc/UTC". It fails with
// KindParseUnrecognized for another form and KindParseInvalidDate for a date that does not exist.
func ParseShownUTC(text string) (Instant, error) {
	body, ok := strings.CutSuffix(text, " "+UTCZone)
	if !ok {
		return Instant{}, fail(KindParseUnrecognized, "text")
	}
	t, err := time.Parse(shownForm, body)
	if err != nil {
		var pe *time.ParseError
		if errors.As(err, &pe) && strings.Contains(pe.Message, "out of range") {
			return Instant{}, fail(KindParseInvalidDate, "text")
		}
		return Instant{}, fail(KindParseUnrecognized, "text")
	}
	return Instant{t.Unix()}, nil
}

// EpochSeconds gives the epoch seconds of the instant.
func (i Instant) EpochSeconds() int64 { return i.seconds }

// UTCFields gives [year, month, day, hour, minute, second] in UTC.
func (i Instant) UTCFields() [6]int64 {
	t := time.Unix(i.seconds, 0).UTC()
	return [6]int64{int64(t.Year()), int64(t.Month()), int64(t.Day()), int64(t.Hour()), int64(t.Minute()), int64(t.Second())}
}

// FromTime converts a time.Time to an Instant. The library has whole seconds only: a value with
// nanoseconds, or a year outside 1 to 9999, fails with KindSetInvalidArguments (argument "t").
func FromTime(t time.Time) (Instant, error) {
	if t.Nanosecond() != 0 {
		return Instant{}, fail(KindSetInvalidArguments, "t")
	}
	i, err := FromEpochSeconds(t.Unix())
	if err != nil {
		return Instant{}, fail(KindSetInvalidArguments, "t")
	}
	return i, nil
}

// Time converts the instant to a time.Time in UTC.
func (i Instant) Time() time.Time { return time.Unix(i.seconds, 0).UTC() }

// DateOrder is the order of day, month and year in a written date.
type DateOrder string

// The date orders.
const (
	OrderYMD DateOrder = "ymd"
	OrderDMY DateOrder = "dmy"
	OrderMDY DateOrder = "mdy"
)

// Settings holds the settings of a call. Make it with [NewSettings].
type Settings struct {
	Language   string
	Order      DateOrder
	Holidays   []string
	WorkingDay [2]int // first and last working weekday, 1 = Monday
	now        func() time.Time
}

// Option changes one setting. Options are the way of the Go language to give settings.
type Option func(*Settings)

// NewSettings applies the options to the defaults: English, order ymd, no holidays, Monday to
// Friday, and the clock of the system.
func NewSettings(opts ...Option) Settings {
	s := Settings{Language: "english", Order: OrderYMD, WorkingDay: [2]int{1, 5}, now: time.Now}
	for _, o := range opts {
		o(&s)
	}
	return s
}

// WithLanguage sets the language by name or code, for example "german" or "de".
func WithLanguage(name string) Option { return func(s *Settings) { s.Language = name } }

// WithDateOrder sets the order of day, month and year.
func WithDateOrder(o DateOrder) Option { return func(s *Settings) { s.Order = o } }

// WithHolidays sets the holiday rules.
func WithHolidays(rules ...string) Option { return func(s *Settings) { s.Holidays = rules } }

// WithWorkingDay sets the first and last working weekday (1 = Monday to 7 = Sunday).
func WithWorkingDay(first, last int) Option {
	return func(s *Settings) { s.WorkingDay = [2]int{first, last} }
}

// WithNow gives the present time. Without it the system clock is used.
func WithNow(t time.Time) Option { return func(s *Settings) { s.now = func() time.Time { return t } } }

// Now gives the present time of the settings as an Instant: the given time, or the system clock
// when the caller left it out. It fails when the time is not a whole second inside the years 1
// to 9999; the system clock is cut to whole seconds.
func (s Settings) Now() (Instant, error) {
	t := s.now()
	return FromTime(t.Truncate(time.Second))
}

// CanonicalZone gives the name of the zone that holds the data of name, following links. It
// fails with KindConvertUnknownZone (argument "name") for an unknown name.
func CanonicalZone(name string) (string, error) {
	if target, ok := zoneLinks[name]; ok {
		name = target
	}
	for _, z := range zoneNames {
		if z == name {
			return name, nil
		}
	}
	return "", fail(KindConvertUnknownZone, "name")
}

// LanguageNames gives the table of a language by name or code: 12 months then 7 weekdays, each
// with the full name first and the short forms after it. It fails with KindSetUnknownOption
// (argument "language") for an unknown language.
func LanguageNames(language string) ([][]string, error) {
	table, ok := languageTables[languageAliases[strings.ToLower(language)]]
	if !ok {
		return nil, fail(KindSetUnknownOption, "language")
	}
	return table, nil
}
