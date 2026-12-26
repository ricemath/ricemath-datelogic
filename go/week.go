package datelogic

import "strings"

// WeekOneKind tells how a WeekOneRule picks the first week of a year.
type WeekOneKind uint8

// The kinds of week-one rule.
const (
	// WeekOneJanuary: week one holds the given day of January (N = 1 to 7).
	WeekOneJanuary WeekOneKind = iota
	// WeekOneWeekday: week one holds the first day of January that has weekday N.
	WeekOneWeekday
	// WeekOneFirstWeekday: week one holds the first day of January with the first weekday.
	WeekOneFirstWeekday
)

// WeekOneRule is the rule that selects week one of a year.
type WeekOneRule struct {
	Kind WeekOneKind
	N    uint8
}

// WeekOneRuleParse reads "jan1".."jan7", "dow1".."dow7" or "firstweekday" (any case). Another
// text fails with KindSetUnknownOption (argument "text").
func WeekOneRuleParse(text string) (WeekOneRule, error) {
	lower := strings.ToLower(text)
	if lower == "firstweekday" {
		return WeekOneRule{Kind: WeekOneFirstWeekday}, nil
	}
	digit := func(rest string) (uint8, bool) {
		if len(rest) == 1 && rest[0] >= '1' && rest[0] <= '7' {
			return rest[0] - '0', true
		}
		return 0, false
	}
	if rest, ok := strings.CutPrefix(lower, "jan"); ok {
		if n, ok := digit(rest); ok {
			return WeekOneRule{Kind: WeekOneJanuary, N: n}, nil
		}
	}
	if rest, ok := strings.CutPrefix(lower, "dow"); ok {
		if n, ok := digit(rest); ok {
			return WeekOneRule{Kind: WeekOneWeekday, N: n}, nil
		}
	}
	return WeekOneRule{}, fail(KindSetUnknownOption, "text")
}

// WeekRules is the first weekday of a week (1 Monday to 7 Sunday) and the week-one rule. The
// zero value is not valid; use [DefaultWeekRules] or [NewWeekRules].
type WeekRules struct {
	first uint8
	rule  WeekOneRule
}

// DefaultWeekRules gives the ISO rules: weeks start on Monday and week one holds 4 January.
func DefaultWeekRules() WeekRules {
	return WeekRules{first: 1, rule: WeekOneRule{Kind: WeekOneJanuary, N: 4}}
}

// NewWeekRules checks the first weekday (1 to 7). It fails with KindSetUnknownOption (argument
// "first_weekday") otherwise.
func NewWeekRules(firstWeekday int64, rule WeekOneRule) (WeekRules, error) {
	if firstWeekday < 1 || firstWeekday > 7 {
		return WeekRules{}, fail(KindSetUnknownOption, "first_weekday")
	}
	return WeekRules{first: uint8(firstWeekday), rule: rule}, nil
}

// FirstWeekday gives the first weekday of a week.
func (r WeekRules) FirstWeekday() uint8 { return r.first }

// Rule gives the week-one rule.
func (r WeekRules) Rule() WeekOneRule { return r.rule }

// WithFirstWeekday gives the rules with another first weekday.
func (r WeekRules) WithFirstWeekday(firstWeekday int64) (WeekRules, error) {
	return NewWeekRules(firstWeekday, r.rule)
}

// WeekYearStartNumber gives the day number of the first day of week one of a year.
func (r WeekRules) WeekYearStartNumber(year int64) (int64, error) {
	wd, err := Weekday(year, 1, 1)
	if err != nil {
		return 0, err
	}
	jan1, first := int64(wd), int64(r.first)
	var target int64
	switch r.rule.Kind {
	case WeekOneJanuary:
		target = int64(r.rule.N)
	case WeekOneWeekday:
		target = 1 + mod(int64(r.rule.N)-jan1, 7)
	default:
		target = 1 + mod(first-jan1, 7)
	}
	targetWeekday := mod(jan1-1+target-1, 7) + 1
	n, err := DayNumber(year, 1, target)
	if err != nil {
		return 0, err
	}
	return n - mod(targetWeekday-first, 7), nil
}

// WeekYearStart gives the date of the first day of week one of a year.
func (r WeekRules) WeekYearStart(year int64) (y, m, d int64, err error) {
	n, err := r.WeekYearStartNumber(year)
	if err != nil {
		return 0, 0, 0, err
	}
	return DateOfDayNumber(n)
}

// WeeksInYear gives the number of weeks (52 or 53) of a week year.
func (r WeekRules) WeeksInYear(year int64) (int64, error) {
	if year == 1<<63-1 {
		return 0, fail(KindSetInvalidDate, "year")
	}
	next, err := r.WeekYearStartNumber(year + 1)
	if err != nil {
		return 0, err
	}
	cur, err := r.WeekYearStartNumber(year)
	if err != nil {
		return 0, err
	}
	return div(next-cur, 7), nil
}

// WeekPair gives the week year and the week number of a date.
func (r WeekRules) WeekPair(year, month, day int64) (weekYear, week int64, err error) {
	number, err := DayNumber(year, month, day)
	if err != nil {
		return 0, 0, err
	}
	next, err := r.WeekYearStartNumber(year + 1)
	if err != nil {
		return 0, 0, err
	}
	cur, err := r.WeekYearStartNumber(year)
	if err != nil {
		return 0, 0, err
	}
	weekYear = year
	if number >= next {
		weekYear = year + 1
	} else if number < cur {
		weekYear = year - 1
	}
	start, err := r.WeekYearStartNumber(weekYear)
	if err != nil {
		return 0, 0, err
	}
	return weekYear, div(number-start, 7) + 1, nil
}

// WeekInCalendarYear gives the week number inside the calendar year: 0 before week one and 53
// after the last week.
func (r WeekRules) WeekInCalendarYear(year, month, day int64) (int64, error) {
	number, err := DayNumber(year, month, day)
	if err != nil {
		return 0, err
	}
	next, err := r.WeekYearStartNumber(year + 1)
	if err != nil {
		return 0, err
	}
	if number >= next {
		return 53, nil
	}
	start, err := r.WeekYearStartNumber(year)
	if err != nil {
		return 0, err
	}
	if number < start {
		return 0, nil
	}
	return div(number-start, 7) + 1, nil
}

// WeekStart gives the first day of a week. A week outside 1 to 53 fails with
// KindSetInvalidArguments (argument "week").
func (r WeekRules) WeekStart(weekYear, week int64) (y, m, d int64, err error) {
	if week < 1 || week > 53 {
		return 0, 0, 0, fail(KindSetInvalidArguments, "week")
	}
	n, err := r.WeekYearStartNumber(weekYear)
	if err != nil {
		return 0, 0, 0, err
	}
	return DateOfDayNumber(n + (week-1)*7)
}
