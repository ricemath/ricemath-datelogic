package datelogic

import (
	"math"
	"math/big"
	"strconv"
	"strings"
	"unicode"
)

// MaxField is the largest absolute value of a field of an Interval.
const MaxField int64 = 1_000_000_000_000_000

const weekSeconds int64 = 604_800

var standardSeconds = [7]int64{31_556_952, 2_629_746, 604_800, 86_400, 3_600, 60, 1}

// fieldLetters are the unit letters of the seven fields of an interval.
var fieldLetters = [7]byte{'y', 'M', 'w', 'd', 'h', 'm', 's'}

// IntervalCalc is the way that a pattern directive groups the fields.
type IntervalCalc int

// The grouping modes of a pattern.
const (
	IntervalCalcExact IntervalCalc = iota
	IntervalCalcSemi
	IntervalCalcApprox
)

// IntervalCalcFromName gives the grouping mode of a lower case name: exact, semi or approx.
func IntervalCalcFromName(name string) (IntervalCalc, bool) {
	switch name {
	case "exact":
		return IntervalCalcExact, true
	case "semi":
		return IntervalCalcSemi, true
	case "approx":
		return IntervalCalcApprox, true
	}
	return 0, false
}

// IntervalMode tells if the units are calendar time or working time.
type IntervalMode int

// The modes of an interval.
const (
	IntervalStandard IntervalMode = iota
	IntervalBusiness
)

// Name gives the name of the mode: standard or business.
func (m IntervalMode) Name() string {
	if m == IntervalBusiness {
		return "business"
	}
	return "standard"
}

// IntervalKind is the type of an interval.
type IntervalKind int

// The types of an interval.
const (
	IntervalExact IntervalKind = iota
	IntervalSemi
	IntervalApprox
	IntervalEstimated
)

// Name gives the name of the type.
func (k IntervalKind) Name() string {
	return [...]string{"exact", "semi", "approx", "estimated"}[k]
}

// IntervalKindFromName reads a type name, without regard to ASCII case.
func IntervalKindFromName(name string) (IntervalKind, bool) {
	switch asciiLower(name) {
	case "exact":
		return IntervalExact, true
	case "semi":
		return IntervalSemi, true
	case "approx":
		return IntervalApprox, true
	case "estimated":
		return IntervalEstimated, true
	}
	return 0, false
}

func asciiLower(s string) string {
	b := []byte(s)
	for i, c := range b {
		if c >= 'A' && c <= 'Z' {
			b[i] = c + 32
		}
	}
	return string(b)
}

// Schedule is the length of a working day and of a working week.
type Schedule struct{ daySeconds, weekDays int64 }

// NewSchedule checks day_seconds (1 to 86400) and week_days (1 to 7).
func NewSchedule(daySeconds, weekDays int64) (Schedule, error) {
	if daySeconds < 1 || daySeconds > 86_400 || weekDays < 1 || weekDays > 7 {
		return Schedule{}, fail(KindSetInvalidArguments, "")
	}
	return Schedule{daySeconds, weekDays}, nil
}

// StandardWeek is the schedule of 28800 seconds a day and 5 days a week.
func StandardWeek() Schedule { return Schedule{28_800, 5} }

// DaySeconds is the length of a working day in seconds.
func (s Schedule) DaySeconds() int64 { return s.daySeconds }

// WeekDays is the number of working days in a week.
func (s Schedule) WeekDays() int64 { return s.weekDays }

// units gives the length of each field in the unit of the denominator, and the denominator.
func (s Schedule) units(mode IntervalMode) ([7]int64, int64) {
	if mode == IntervalStandard {
		return standardSeconds, 1
	}
	ds, wd := s.daySeconds, s.weekDays
	return [7]int64{
		standardSeconds[0] * wd * ds, standardSeconds[1] * wd * ds, wd * ds * weekSeconds,
		ds * weekSeconds, 3_600 * weekSeconds, 60 * weekSeconds, weekSeconds,
	}, weekSeconds
}

func (s Schedule) dayHours(mode IntervalMode) int64 {
	if mode == IntervalStandard {
		return 24
	}
	if h := s.daySeconds / 3600; h > 1 {
		return h
	}
	return 1
}

// IntervalParseOptions are the options of reading interval text.
type IntervalParseOptions struct {
	// ModeWord is the mode word of the older positional argument: "standard", an empty text or
	// "nonormalize" select the standard mode, any other word the business mode.
	ModeWord string
	// NoNormalize keeps the fields as written.
	NoNormalize bool
	// Kind is a type that the caller selects, instead of the type that the text has. It can be nil.
	Kind *IntervalKind
}

// IntervalChange is one named entry of a change of an interval. Value is an int64, an int, a
// float64, a string or a []any of these.
type IntervalChange struct {
	Name  string
	Value any
}

// Interval is a difference of seven fields: years, months, weeks, days, hours, minutes, seconds.
type Interval struct {
	fields [7]int64
	mode   IntervalMode
	kind   IntervalKind
}

func defaultKind(f [7]int64, mode IntervalMode) IntervalKind {
	idx := -1
	for i, v := range f {
		if v != 0 {
			idx = i
			break
		}
	}
	switch {
	case idx < 0:
		return IntervalExact
	case idx <= 1:
		return IntervalApprox
	case mode == IntervalBusiness:
		return IntervalExact
	case idx <= 3:
		return IntervalSemi
	}
	return IntervalExact
}

func within(f [7]int64) error {
	for _, v := range f {
		if v > MaxField || v < -MaxField {
			return fail(KindSetInvalidArguments, "")
		}
	}
	return nil
}

func toField(v *big.Int) (int64, error) {
	if !v.IsInt64() || v.Int64() > MaxField || v.Int64() < -MaxField {
		return 0, fail(KindSetInvalidArguments, "")
	}
	return v.Int64(), nil
}

func satInt64(f float64) int64 {
	switch {
	case f != f:
		return 0
	case f >= 9.223372036854775807e18:
		return math.MaxInt64
	case f <= -9.223372036854775808e18:
		return math.MinInt64
	}
	return int64(f)
}

func big64(v int64) *big.Int { return big.NewInt(v) }

func bigFloat(v *big.Int) float64 {
	f, _ := new(big.Float).SetInt(v).Float64()
	return f
}

func hasKindWithoutCalendar(kind IntervalKind, f [7]int64) bool {
	return (kind == IntervalExact || kind == IntervalSemi) && (f[0] != 0 || f[1] != 0)
}

// IntervalZero is the interval of zero length: standard mode, exact type.
func IntervalZero() Interval { return Interval{} }

// NewInterval makes an interval. The years and months must be zero for an exact or semi type.
func NewInterval(fields [7]int64, mode IntervalMode, kind IntervalKind) (Interval, error) {
	if err := within(fields); err != nil {
		return Interval{}, err
	}
	if hasKindWithoutCalendar(kind, fields) {
		return Interval{}, fail(KindSetInvalidArguments, "")
	}
	return Interval{fields, mode, kind}, nil
}

// Fields gives the seven fields.
func (iv Interval) Fields() [7]int64 { return iv.fields }

// Mode gives the mode.
func (iv Interval) Mode() IntervalMode { return iv.mode }

// Kind gives the type.
func (iv Interval) Kind() IntervalKind { return iv.kind }

// FieldText gives the seven fields as y:M:w:d:h:m:s.
func (iv Interval) FieldText() string {
	parts := make([]string, 7)
	for i, v := range iv.fields {
		parts[i] = strconv.FormatInt(v, 10)
	}
	return strings.Join(parts, ":")
}

func absStr(v int64) string {
	if v < 0 {
		return new(big.Int).Neg(big64(v)).String()
	}
	return strconv.FormatInt(v, 10)
}

// Text gives the fields where a field of the same sign as the one before has no sign.
func (iv Interval) Text() string {
	parts := make([]string, 7)
	prev, havePrev := false, false
	for i, f := range iv.fields {
		if f != 0 && havePrev && prev == (f < 0) {
			parts[i] = absStr(f)
		} else {
			parts[i] = strconv.FormatInt(f, 10)
		}
		if f != 0 {
			prev, havePrev = f < 0, true
		}
	}
	return strings.Join(parts, ":")
}

// TextCarry gives the fields with a sign only where the sign changes.
func (iv Interval) TextCarry() string {
	parts := make([]string, 7)
	negative := false
	for i, f := range iv.fields {
		if f != 0 && (f < 0) != negative {
			negative = f < 0
			if negative {
				parts[i] = strconv.FormatInt(f, 10)
			} else {
				parts[i] = "+" + strconv.FormatInt(f, 10)
			}
		} else {
			parts[i] = absStr(f)
		}
	}
	return strings.Join(parts, ":")
}

var numberWords = [20]string{"zero", "one", "two", "three", "four", "five", "six", "seven", "eight",
	"nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen",
	"eighteen", "nineteen"}
var tensWords = [8]string{"twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"}
var ordinalWords = [10]string{"first", "second", "third", "fourth", "fifth", "sixth", "seventh",
	"eighth", "ninth", "tenth"}

func indexOf(list []string, w string) int {
	for i, x := range list {
		if x == w {
			return i
		}
	}
	return -1
}

func isOrdinalWord(w string) bool { return indexOf(ordinalWords[:], w) >= 0 }

func wordNumber(word string) (int64, bool) {
	if n := indexOf(ordinalWords[:], word); n >= 0 {
		return int64(n + 1), true
	}
	if n := indexOf(numberWords[:], word); n >= 0 {
		return int64(n), true
	}
	tens, ones, hasOnes := word, "", false
	if i := strings.IndexByte(word, '-'); i >= 0 {
		tens, ones, hasOnes = word[:i], word[i+1:], true
	}
	t := indexOf(tensWords[:], tens)
	if t < 0 {
		return 0, false
	}
	base := int64(t+2) * 10
	if !hasOnes {
		return base, true
	}
	n := indexOf(numberWords[:], ones)
	if n < 1 || n >= 10 {
		return 0, false
	}
	return base + int64(n), true
}

func unitOfWord(word string) (int, bool) {
	switch word {
	case "year", "years", "yr", "yrs":
		return 0, true
	case "month", "months":
		return 1, true
	case "week", "weeks", "wk", "wks":
		return 2, true
	case "day", "days":
		return 3, true
	case "hour", "hours", "hr", "hrs":
		return 4, true
	case "minute", "minutes", "min", "mins":
		return 5, true
	case "second", "seconds", "sec", "secs":
		return 6, true
	}
	return 0, false
}

type number struct {
	sign  int // 0 none, 1 plus, 2 minus
	whole int64
	frac  float64
}

func digitsOnly(s string) bool {
	for i := 0; i < len(s); i++ {
		if s[i] < '0' || s[i] > '9' {
			return false
		}
	}
	return true
}

func hasDigit(s string) bool {
	for i := 0; i < len(s); i++ {
		if s[i] >= '0' && s[i] <= '9' {
			return true
		}
	}
	return false
}

func readNumber(token string) (number, bool) {
	var n number
	rest := token
	if strings.HasPrefix(rest, "-") {
		n.sign, rest = 2, rest[1:]
	} else if strings.HasPrefix(rest, "+") {
		n.sign, rest = 1, rest[1:]
	}
	if rest == "" {
		return n, false
	}
	if rest[0] >= '0' && rest[0] <= '9' {
		whole, frac, hasFrac := rest, "", false
		if i := strings.IndexByte(rest, '.'); i >= 0 {
			whole, frac, hasFrac = rest[:i], rest[i+1:], true
		}
		if whole == "" || len(whole) > 12 || !digitsOnly(whole) {
			return n, false
		}
		n.whole, _ = strconv.ParseInt(whole, 10, 64)
		if hasFrac {
			if frac == "" || len(frac) > 12 || !digitsOnly(frac) {
				return n, false
			}
			f, err := strconv.ParseFloat("0."+frac, 64)
			if err != nil {
				return n, false
			}
			n.frac = f
		}
		return n, true
	}
	w, ok := wordNumber(rest)
	n.whole = w
	return n, ok
}

// IntervalParse reads interval text in English, such as "2 days ago", "1.5 hours" or "1:02:03".
// The error is parse/empty-duration for an empty text and parse/invalid-duration for a text
// that is not a duration.
func IntervalParse(text string, options IntervalParseOptions, schedule Schedule) (Interval, error) {
	bad := fail(KindParseInvalidDuration, "")
	tokens := strings.Fields(strings.ToLower(strings.ReplaceAll(text, ",", " ")))
	if len(tokens) == 0 {
		return Interval{}, fail(KindParseEmptyDuration, "")
	}
	negate := false
	n := len(tokens)
	switch {
	case n >= 2 && tokens[n-2] == "from" && tokens[n-1] == "now":
		tokens = tokens[:n-2]
	case n >= 2 && tokens[n-1] == "later":
		tokens = tokens[:n-1]
	case tokens[n-1] == "ago":
		negate = true
		tokens = tokens[:n-1]
	}
	if len(tokens) > 0 && tokens[0] == "in" {
		tokens = tokens[1:]
	}
	qualified := false
	if len(tokens) > 0 && (tokens[0] == "exactly" || tokens[0] == "approximately") {
		qualified = true
		tokens = tokens[1:]
	}
	business := false
	kept := tokens[:0:0]
	for _, t := range tokens {
		if t == "business" {
			business = true
		} else {
			kept = append(kept, t)
		}
	}
	tokens = kept
	if len(tokens) == 0 || (qualified && business) {
		return Interval{}, bad
	}
	var whole [7]int64
	var frac [7]float64
	colon := false
	for _, t := range tokens {
		colon = colon || strings.Contains(t, ":")
	}
	single, singleOK := number{}, false
	if len(tokens) == 1 {
		single, singleOK = readNumber(tokens[0])
	}
	switch {
	case colon:
		if len(tokens) != 1 {
			return Interval{}, bad
		}
		if err := readColons(tokens[0], &whole, &frac); err != nil {
			return Interval{}, err
		}
	case len(tokens) == 1 && singleOK && single.frac == 0 && !isOrdinalWord(tokens[0]):
		if hasDigit(tokens[0]) {
			if err := readColons(tokens[0], &whole, &frac); err != nil {
				return Interval{}, err
			}
		} else if single.sign == 2 {
			whole[6] = -single.whole
		} else {
			whole[6] = single.whole
		}
	default:
		if err := readWords(tokens, &whole, &frac); err != nil {
			return Interval{}, err
		}
	}
	if business && options.ModeWord == "standard" {
		return Interval{}, bad
	}
	mode := IntervalStandard
	if business || (options.ModeWord != "" && options.ModeWord != "standard" && options.ModeWord != "nonormalize") {
		mode = IntervalBusiness
	}
	noNormalize := options.NoNormalize || options.ModeWord == "nonormalize"
	fields, err := spreadFractions(whole, frac, mode, schedule)
	if err != nil {
		return Interval{}, err
	}
	if negate {
		for i := range fields {
			fields[i] = -fields[i]
		}
	}
	if err := within(fields); err != nil {
		return Interval{}, err
	}
	kind := defaultKind(fields, mode)
	for _, f := range frac {
		if f != 0 {
			kind = IntervalEstimated
			break
		}
	}
	if options.Kind != nil {
		kind = *options.Kind
	}
	iv := Interval{fields, mode, kind}
	if !noNormalize {
		return iv.Normalized(schedule)
	}
	return iv, nil
}

func readColons(token string, whole *[7]int64, frac *[7]float64) error {
	bad := fail(KindParseInvalidDuration, "")
	parts := strings.Split(token, ":")
	if len(parts) > 7 {
		return bad
	}
	if len(parts) == 7 {
		for _, p := range parts {
			if p == "" {
				return bad
			}
		}
	}
	negative, any := false, false
	offset := 7 - len(parts)
	for i, p := range parts {
		if p == "" {
			continue
		}
		n, ok := readNumber(p)
		if !ok || !hasDigit(p) {
			return bad
		}
		for _, r := range p {
			if unicode.IsLetter(r) {
				return bad
			}
		}
		if n.sign != 0 {
			negative = n.sign == 2
		}
		if negative {
			whole[offset+i], frac[offset+i] = -n.whole, -n.frac
		} else {
			whole[offset+i], frac[offset+i] = n.whole, n.frac
		}
		any = true
	}
	if !any {
		return bad
	}
	return nil
}

func readWords(tokens []string, whole *[7]int64, frac *[7]float64) error {
	bad := fail(KindParseInvalidDuration, "")
	seen, haveSeen, prevNeg := 0, false, false
	for at := 0; at < len(tokens); {
		n, ok := readNumber(tokens[at])
		if !ok {
			return bad
		}
		unit, hasUnit := 0, false
		if at+1 < len(tokens) {
			u, ok := unitOfWord(tokens[at+1])
			if !ok {
				return bad
			}
			unit, hasUnit = u, true
		}
		var index int
		switch {
		case hasUnit:
			index = unit
		case haveSeen && seen < 6:
			index = seen + 1
		default:
			return bad
		}
		if haveSeen && index <= seen {
			return bad
		}
		negative := prevNeg && haveSeen
		if n.sign != 0 {
			negative = n.sign == 2
		}
		if negative {
			whole[index], frac[index] = -n.whole, -n.frac
		} else {
			whole[index], frac[index] = n.whole, n.frac
		}
		prevNeg, seen, haveSeen = negative, index, true
		if hasUnit {
			at += 2
		} else {
			at++
		}
	}
	return nil
}

func spreadFractions(whole [7]int64, frac [7]float64, mode IntervalMode, s Schedule) ([7]int64, error) {
	dayHours := float64(s.dayHours(mode))
	monthDays, weekDays := 30.436_875, 7.0
	if mode == IntervalBusiness {
		wd := float64(s.weekDays)
		monthDays, weekDays = 365.2425*wd/7.0/12.0, wd
	}
	ratio := [7]float64{12.0, monthDays, weekDays, dayHours, 60.0, 60.0, 1.0}
	target := [7]int{1, 3, 3, 4, 5, 6, 6}
	written := frac[6]
	for i := 0; i < 7; i++ {
		f := frac[i]
		if f == 0 {
			continue
		}
		moved := f * ratio[i]
		if i == 6 {
			if math.Abs(f-written) < 1e-12 {
				whole[6] += satInt64(math.Trunc(moved))
			} else {
				whole[6] += satInt64(math.Round(moved))
			}
			continue
		}
		t := target[i]
		step := satInt64(math.Trunc(moved))
		sum := whole[t] + step
		if (step > 0 && sum < whole[t]) || (step < 0 && sum > whole[t]) {
			return whole, fail(KindParseInvalidDuration, "")
		}
		whole[t] = sum
		frac[t] += moved - math.Trunc(moved)
	}
	return whole, nil
}

// Normalized carries the fields so that each is in its range. The error is set/invalid-arguments
// when a field would be larger than MaxField.
func (iv Interval) Normalized(schedule Schedule) (Interval, error) {
	var f [7]*big.Int
	for i, v := range iv.fields {
		f[i] = big64(v)
	}
	months := new(big.Int).Add(new(big.Int).Mul(f[0], big64(12)), f[1])
	f[0], f[1] = new(big.Int).Quo(months, big64(12)), new(big.Int).Rem(months, big64(12))
	clock := new(big.Int).Mul(f[4], big64(3600))
	clock.Add(clock, new(big.Int).Mul(f[5], big64(60))).Add(clock, f[6])
	var day, week int64
	var total *big.Int
	switch {
	case iv.mode == IntervalStandard && iv.kind == IntervalExact:
		total = clock
	case iv.mode == IntervalStandard:
		day, week = 86_400, 7*86_400
		total = new(big.Int).Mul(new(big.Int).Add(new(big.Int).Mul(f[2], big64(7)), f[3]), big64(86_400))
		total.Add(total, clock)
	default:
		day = schedule.daySeconds
		if day < 1 {
			day = 1
		}
		total = new(big.Int).Add(new(big.Int).Mul(f[3], big64(day)), clock)
	}
	rest := total
	if week > 0 {
		f[2] = new(big.Int).Quo(rest, big64(week))
		rest = new(big.Int).Rem(rest, big64(week))
	}
	if day > 0 {
		f[3] = new(big.Int).Quo(rest, big64(day))
		rest = new(big.Int).Rem(rest, big64(day))
	}
	f[4] = new(big.Int).Quo(rest, big64(3600))
	f[5] = new(big.Int).Quo(new(big.Int).Rem(rest, big64(3600)), big64(60))
	f[6] = new(big.Int).Rem(rest, big64(60))
	out := iv
	for i := range f {
		v, err := toField(f[i])
		if err != nil {
			return Interval{}, err
		}
		out.fields[i] = v
	}
	return out, nil
}

func (iv Interval) totalSeconds(s Schedule) *big.Int {
	units, den := s.units(iv.mode)
	sum := new(big.Int)
	for i, f := range iv.fields {
		sum.Add(sum, new(big.Int).Mul(big64(f), big64(units[i])))
	}
	return sum.Quo(sum, big64(den))
}

// LengthSeconds gives the length of the interval in seconds of its mode (working seconds in
// the business mode), cut toward zero.
func (iv Interval) LengthSeconds(schedule Schedule) *big.Int { return iv.totalSeconds(schedule) }

// WithDefaultKind gives the interval with the type that its fields have by default.
func (iv Interval) WithDefaultKind() Interval {
	iv.kind = defaultKind(iv.fields, iv.mode)
	return iv
}

// WithFields gives the interval with other fields, the same mode and the default type.
func (iv Interval) WithFields(fields [7]int64) (Interval, error) {
	if err := within(fields); err != nil {
		return Interval{}, err
	}
	return Interval{fields, iv.mode, defaultKind(fields, iv.mode)}, nil
}

func fieldOfName(name string) (int, bool) {
	switch name {
	case "y", "year", "years":
		return 0, true
	case "m", "month", "months":
		return 1, true
	case "w", "week", "weeks":
		return 2, true
	case "d", "day", "days":
		return 3, true
	case "h", "hour", "hours":
		return 4, true
	case "mn", "min", "minute", "minutes":
		return 5, true
	case "s", "sec", "second", "seconds":
		return 6, true
	}
	return 0, false
}

// numericEntry reads an integer or a finite float of less than 1e15; frac is the fraction part.
func numericEntry(v any) (whole int64, frac float64, ok bool) {
	switch x := v.(type) {
	case int64:
		return x, 0, true
	case int:
		return int64(x), 0, true
	case float64:
		if !math.IsInf(x, 0) && !math.IsNaN(x) && math.Abs(x) < 1e15 {
			t := math.Trunc(x)
			return int64(t), x - t, true
		}
	}
	return 0, 0, false
}

// Change applies named entries (delta, normal, business, standard, mode, type, nonorm,
// nonormalize, or a field name) to the interval, as the Rust function does.
func (iv Interval) Change(entries []IntervalChange, noNormalize bool, schedule Schedule) (Interval, error) {
	invalid := fail(KindSetInvalidArguments, "")
	var names []string
	for _, e := range entries {
		lower := asciiLower(e.Name)
		if indexOf(names, lower) >= 0 {
			return Interval{}, invalid
		}
		names = append(names, lower)
	}
	fields, mode := iv.fields, iv.mode
	var kind *IntervalKind
	modeNamed, fieldNamed, changedList := false, false, false
	listNamed := ""
	skip := noNormalize
	var frac [7]float64
	for i, name := range names {
		entry := entries[i].Value
		switch name {
		case "delta", "normal", "business", "standard":
			if listNamed != "" || fieldNamed {
				return Interval{}, invalid
			}
			items, ok := entry.([]any)
			if !ok || len(items) != 7 {
				return Interval{}, invalid
			}
			for j, item := range items {
				w, f, ok := numericEntry(item)
				if !ok {
					return Interval{}, fail(KindSetNonNumericField, "")
				}
				fields[j], frac[j] = w, f
			}
			switch name {
			case "business", "standard":
				listNamed = name
			default:
				listNamed = "keep"
			}
			changedList = true
		case "mode":
			word, ok := entry.(string)
			if !ok {
				return Interval{}, fail(KindSetUnknownMode, "")
			}
			switch asciiLower(word) {
			case "standard":
				mode = IntervalStandard
			case "business":
				mode = IntervalBusiness
			default:
				return Interval{}, fail(KindSetUnknownMode, "")
			}
			modeNamed = true
		case "type":
			word, ok := entry.(string)
			if !ok {
				return Interval{}, fail(KindSetUnknownMode, "")
			}
			k, ok := IntervalKindFromName(word)
			if !ok {
				return Interval{}, fail(KindSetUnknownMode, "")
			}
			kind = &k
		case "nonorm", "nonormalize":
			w, _, ok := numericEntry(entry)
			if _, isInt := entry.(int64); !isInt {
				if _, isInt = entry.(int); !isInt {
					ok = false
				}
			}
			if !ok {
				return Interval{}, fail(KindSetNonNumericOption, "")
			}
			skip = skip || w != 0
		default:
			index, ok := fieldOfName(name)
			if !ok {
				return Interval{}, fail(KindSetUnknownField, "")
			}
			if listNamed != "" {
				return Interval{}, invalid
			}
			fieldNamed = true
			w, f, ok := numericEntry(entry)
			if !ok {
				return Interval{}, fail(KindSetNonNumericOption, "")
			}
			fields[index], frac[index] = w, f
		}
	}
	if listNamed == "business" || listNamed == "standard" {
		if modeNamed {
			return Interval{}, invalid
		}
		mode = IntervalStandard
		if listNamed == "business" {
			mode = IntervalBusiness
		}
	}
	if err := within(fields); err != nil {
		return Interval{}, err
	}
	fractional := false
	for _, f := range frac {
		fractional = fractional || f != 0
	}
	resKind := iv.kind
	if fractional {
		var err error
		if fields, err = spreadFractions(fields, frac, mode, schedule); err != nil {
			return Interval{}, err
		}
		if err = within(fields); err != nil {
			return Interval{}, err
		}
		resKind = IntervalEstimated
	}
	result := Interval{fields, mode, resKind}
	if changedList {
		result.kind = defaultKind(fields, mode)
	}
	if !skip {
		var err error
		if result, err = result.Normalized(schedule); err != nil {
			return Interval{}, err
		}
	}
	if kind != nil {
		result.kind = *kind
	} else if hasKindWithoutCalendar(result.kind, result.fields) {
		result.kind = IntervalApprox
	}
	if hasKindWithoutCalendar(result.kind, result.fields) {
		return Interval{}, invalid
	}
	if kind != nil && result.kind == IntervalExact && result.mode == IntervalStandard &&
		(result.fields[2] != 0 || result.fields[3] != 0) {
		return Interval{}, invalid
	}
	return result, nil
}

func clockFields(rest *big.Int) [3]*big.Int {
	return [3]*big.Int{
		new(big.Int).Quo(rest, big64(3600)),
		new(big.Int).Quo(new(big.Int).Rem(rest, big64(3600)), big64(60)),
		new(big.Int).Rem(rest, big64(60)),
	}
}

func (iv Interval) lengths(s Schedule) [7]float64 {
	if iv.mode == IntervalStandard {
		return [7]float64{31_556_952.0, 2_629_746.0, 604_800.0, 86_400.0, 3600.0, 60.0, 1.0}
	}
	ds, wd := float64(s.daySeconds), float64(s.weekDays)
	yearDays := 365.2425 * wd / 7.0
	return [7]float64{yearDays * ds, yearDays / 12.0 * ds, wd * ds, ds, 3600.0, 60.0, 1.0}
}

func (iv Interval) floatSeconds(s Schedule) float64 {
	sum := 0.0
	for i, l := range iv.lengths(s) {
		sum += float64(iv.fields[i]) * l
	}
	return sum
}

func (iv Interval) estimated(s Schedule) Interval {
	lengths := iv.lengths(s)
	rest := iv.floatSeconds(s)
	var fields [7]int64
	for i, l := range lengths {
		part := math.Trunc(rest / l)
		rest -= part * l
		fields[i] = satInt64(part)
	}
	return Interval{fields, iv.mode, IntervalEstimated}
}

// Convert gives the interval of the same length in another type.
func (iv Interval) Convert(kind IntervalKind, schedule Schedule) Interval {
	total := iv.totalSeconds(schedule)
	day, weekDays := big64(86_400), big64(7)
	if iv.mode == IntervalBusiness {
		day, weekDays = big64(schedule.daySeconds), big64(schedule.weekDays)
	}
	var f [7]*big.Int
	for i := range f {
		f[i] = new(big.Int)
	}
	setClock := func(rest *big.Int) {
		c := clockFields(rest)
		f[4], f[5], f[6] = c[0], c[1], c[2]
	}
	setDays := func(days, rest *big.Int) {
		f[2] = new(big.Int).Quo(days, weekDays)
		f[3] = new(big.Int).Rem(days, weekDays)
		setClock(rest)
	}
	switch {
	case kind == IntervalExact && iv.mode == IntervalStandard:
		setClock(total)
	case kind == IntervalExact:
		f[3] = new(big.Int).Quo(total, day)
		setClock(new(big.Int).Rem(total, day))
	case kind == IntervalApprox && iv.kind != IntervalEstimated:
		moved := iv
		moved.kind = kind
		if out, err := moved.Normalized(schedule); err == nil {
			return out
		}
		return iv
	case kind == IntervalApprox:
		fl, _ := new(big.Float).SetFloat64(math.Trunc(iv.floatSeconds(schedule))).Int(nil)
		setDays(new(big.Int).Quo(fl, day), new(big.Int).Rem(fl, day))
	case kind == IntervalSemi:
		setDays(new(big.Int).Quo(total, day), new(big.Int).Rem(total, day))
	default:
		return iv.estimated(schedule)
	}
	var fields [7]int64
	for i, v := range f {
		if v.IsInt64() {
			fields[i] = v.Int64()
		}
	}
	return Interval{fields, iv.mode, kind}
}

// Combine adds or subtracts another interval of the same mode. The error is
// calculate/unusable-operand for different modes.
func (iv Interval) Combine(other Interval, subtract, normalize bool, schedule Schedule) (Interval, error) {
	if iv.mode != other.mode {
		return Interval{}, fail(KindCalculateUnusableOperand, "")
	}
	var fields [7]int64
	for i := range fields {
		v := new(big.Int)
		if subtract {
			v.Sub(big64(iv.fields[i]), big64(other.fields[i]))
		} else {
			v.Add(big64(iv.fields[i]), big64(other.fields[i]))
		}
		var err error
		if fields[i], err = toField(v); err != nil {
			return Interval{}, err
		}
	}
	out := Interval{fields, iv.mode, defaultKind(fields, iv.mode)}
	if normalize {
		return out.Normalized(schedule)
	}
	return out, nil
}

// Compare gives -1, 0 or 1 for the lengths of two intervals of the same mode.
func (iv Interval) Compare(other Interval, schedule Schedule) (int, error) {
	if iv.mode != other.mode {
		return 0, fail(KindCalculateUnusableOperand, "")
	}
	return iv.totalSeconds(schedule).Cmp(other.totalSeconds(schedule)), nil
}

// Render writes the interval by a pattern with % directives (%yv, %syy, %Dt and the others).
// Text that is not a directive is kept.
func (iv Interval) Render(pattern string, schedule Schedule) string {
	return iv.renderInner([]rune(pattern), schedule, nil, 0)
}

// RenderWith is Render with the grouping mode and the default number of decimals that the
// directives with d, h or t after the unit letter use.
func (iv Interval) RenderWith(pattern string, schedule Schedule, calc IntervalCalc, decimals int) string {
	c := calc
	return iv.renderInner([]rune(pattern), schedule, &c, decimals)
}

func (iv Interval) renderInner(chars []rune, s Schedule, calc *IntervalCalc, decimals int) string {
	var out strings.Builder
	for at := 0; at < len(chars); {
		switch {
		case chars[at] != '%':
			out.WriteRune(chars[at])
			at++
		case at+1 < len(chars) && chars[at+1] == '%':
			out.WriteByte('%')
			at += 2
		default:
			if text, next, ok := iv.directive(chars, at+1, s, calc, decimals); ok {
				out.WriteString(text)
				at = next
			} else {
				out.WriteByte('%')
				at++
			}
		}
	}
	return out.String()
}

type style struct {
	plus  bool
	side  rune
	zero  bool
	width int // -1 for none
}

func (st style) finish(sign, body string, zeroAllowed bool) string {
	length := len([]rune(sign)) + len([]rune(body))
	if st.width < 0 || st.width <= length {
		return sign + body
	}
	fill := st.width - length
	switch {
	case st.zero && zeroAllowed:
		return sign + strings.Repeat("0", fill) + body
	case st.side == '>':
		return sign + body + strings.Repeat(" ", fill)
	}
	return strings.Repeat(" ", fill) + sign + body
}

func unitIndex(c rune) int {
	for i, l := range fieldLetters {
		if rune(l) == c {
			return i
		}
	}
	return -1
}

func charAt(chars []rune, i int) rune {
	if i < len(chars) {
		return chars[i]
	}
	return -1
}

func (iv Interval) directive(chars []rune, start int, s Schedule, calc *IntervalCalc, decimals int) (string, int, bool) {
	at := start
	st := style{width: -1}
loop:
	for at < len(chars) {
		switch chars[at] {
		case '+':
			st.plus = true
		case '<', '>':
			st.side = chars[at]
		default:
			break loop
		}
		at++
	}
	if charAt(chars, at) == '0' {
		st.zero = true
		at++
	}
	digits := func() (int, bool, bool) { // value (-1 none), present, ok
		begin := at
		for at < len(chars) && chars[at] >= '0' && chars[at] <= '9' {
			at++
		}
		if at == begin {
			return -1, false, true
		}
		if at-begin > 3 {
			return -1, false, false
		}
		v, _ := strconv.Atoi(string(chars[begin:at]))
		return v, true, true
	}
	w, _, ok := digits()
	if !ok {
		return "", 0, false
	}
	st.width = w
	precision := -1
	if charAt(chars, at) == '.' {
		at++
		p, present, ok := digits()
		if !ok || !present {
			return "", 0, false
		}
		precision = p
	}
	unit := func(off int) int { return unitIndex(charAt(chars, at+off)) }
	if charAt(chars, at) == 'D' {
		if precision >= 0 {
			return "", 0, false
		}
		from, to, used := 0, 6, 2
		if charAt(chars, at+1) != 't' {
			from, to, used = unit(1), unit(2), 3
			if from < 0 || to < 0 {
				return "", 0, false
			}
		}
		if from > to {
			return "", 0, false
		}
		return iv.list(from, to, st), at + used, true
	}
	first := unit(0)
	if first < 0 {
		return "", 0, false
	}
	signOf := func(neg bool) string {
		switch {
		case neg:
			return "-"
		case st.plus:
			return "+"
		}
		return ""
	}
	if charAt(chars, at+1) == 'v' {
		if precision >= 0 {
			return "", 0, false
		}
		v := iv.fields[first]
		return st.finish(signOf(v < 0), absStr(v), true), at + 2, true
	}
	units, _ := s.units(iv.mode)
	from, to := unit(1), unit(2)
	if from < 0 || to < 0 {
		if calc == nil {
			return "", 0, false
		}
		kind := charAt(chars, at+1)
		if kind != 'd' && kind != 'h' && kind != 't' {
			return "", 0, false
		}
		v := iv.grouped(first, kind, *calc, units)
		p := decimals
		if precision >= 0 {
			p = precision
		}
		return st.finish(signOf(v < 0), strconv.FormatFloat(math.Abs(v), 'f', p, 64), true), at + 2, true
	}
	if from > to {
		return "", 0, false
	}
	sum := new(big.Int)
	for i := from; i <= to; i++ {
		sum.Add(sum, new(big.Int).Mul(big64(iv.fields[i]), big64(units[i])))
	}
	v := bigFloat(sum) / float64(units[first])
	sign := signOf(v < 0)
	body := numberBody(math.Abs(v), precision, st.width, len(sign))
	return st.finish(sign, body, true), at + 3, true
}

func (iv Interval) grouped(first int, kind rune, calc IntervalCalc, units [7]int64) float64 {
	all := []int{0, 1, 2, 3, 4, 5, 6}
	var groups [][]int
	switch {
	case calc == IntervalCalcApprox:
		groups = [][]int{all}
	case calc == IntervalCalcExact && iv.mode == IntervalStandard:
		groups = [][]int{{0, 1}, {2, 3}, {4, 5, 6}}
	case calc == IntervalCalcSemi && iv.mode == IntervalStandard:
		groups = [][]int{{0, 1}, {2, 3, 4, 5, 6}}
	case calc == IntervalCalcExact:
		groups = [][]int{{0, 1}, {2}, {3, 4, 5, 6}}
	default:
		groups = [][]int{{0, 1}, {2, 3, 4, 5, 6}}
	}
	var group []int
	for _, g := range groups {
		if indexInts(g, first) {
			group = g
			break
		}
	}
	sum := new(big.Int)
	for _, i := range group {
		if (kind == 'd' && i < first) || (kind == 'h' && i > first) {
			continue
		}
		sum.Add(sum, new(big.Int).Mul(big64(iv.fields[i]), big64(units[i])))
	}
	return bigFloat(sum) / float64(units[first])
}

func indexInts(l []int, v int) bool {
	for _, x := range l {
		if x == v {
			return true
		}
	}
	return false
}

func (iv Interval) list(from, to int, st style) string {
	leaders := [7]bool{true, false, true, false, true, false, false}
	if iv.mode == IntervalBusiness {
		leaders = [7]bool{true, false, true, true, false, false, false}
	}
	negative := false
	var parts []string
	for i := 0; i < 7; i++ {
		if iv.fields[i] != 0 {
			negative = iv.fields[i] < 0
		}
		if i < from || i > to {
			continue
		}
		digits := absStr(iv.fields[i])
		if st.plus || i == from || leaders[i] {
			sign := "+"
			if negative {
				sign = "-"
			}
			parts = append(parts, sign+digits)
		} else {
			parts = append(parts, digits)
		}
	}
	return st.finish("", strings.Join(parts, ":"), false)
}

func numberBody(v float64, precision, width, signLen int) string {
	if precision >= 0 {
		return strconv.FormatFloat(v, 'f', precision, 64)
	}
	if width >= 0 {
		intDigits := len(strconv.FormatFloat(math.Trunc(v), 'f', 0, 64))
		room := width - (signLen + intDigits + 1)
		if room < 0 {
			room = 0
		}
		if m := 15 - intDigits; m < room {
			room = m
		}
		if room >= 1 {
			return strconv.FormatFloat(v, 'f', room, 64)
		}
	}
	return general(v)
}

// general writes 15 significant digits without trailing zeros (the form of %.15g).
func general(v float64) string {
	if v == 0 || math.IsInf(v, 0) || math.IsNaN(v) {
		return "0"
	}
	sci := strconv.FormatFloat(v, 'e', 14, 64)
	i := strings.IndexByte(sci, 'e')
	exp, _ := strconv.Atoi(sci[i+1:])
	if exp < -5 || exp >= 15 {
		sign := "+"
		if exp < 0 {
			sign, exp = "-", -exp
		}
		return trimZeros(sci[:i]) + "e" + sign + leftPad2(exp)
	}
	return trimZeros(strconv.FormatFloat(v, 'f', 14-exp, 64))
}

func leftPad2(n int) string {
	if n < 10 {
		return "0" + strconv.Itoa(n)
	}
	return strconv.Itoa(n)
}

func trimZeros(s string) string {
	if strings.Contains(s, ".") {
		return strings.TrimSuffix(strings.TrimRight(s, "0"), ".")
	}
	return s
}
