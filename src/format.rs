//! Rendering dates as text with percent patterns.
//!
//! A pattern is plain text with directives. A directive is `%` and one character, or the
//! selector form `%<X=N>`. The week numbers follow the ISO 8601 week rules that the settings
//! select. The `%l` form follows the six-month rule of the `ls` listing: a date inside six
//! calendar months of the clock shows its time, any other date shows its year.
//!
//! Decisions where the scenarios leave a choice:
//! * A selector that is well formed but outside its domain stays as written.
//! * An unknown directive character is written without the `%`.
//! * A `%` at the end of the pattern gives no text.

use crate::calendar;
use crate::error::{Error, Result};
use crate::language::WordTable;
use crate::parse_text::Parsed;
use crate::settings::{Clock, Context, WeekOneRule as SettingsRule};
use crate::week::{WeekOneRule, WeekRules};
use crate::zone::data::load_zone;
use crate::zone::period::{epoch_from_fields, period_at_utc, period_at_wall};

/// A date with its zone fields, ready to render.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// Local fields: year, month, day, hour, minute, second.
    pub fields: [i64; 6],
    /// The instant, in seconds from 1970-01-01 00:00:00 UTC.
    pub utc: i64,
    /// Seconds east of UTC.
    pub utoff: i32,
    /// True for a daylight saving period.
    pub is_dst: bool,
    /// The zone abbreviation.
    pub abbreviation: String,
    /// The standard offset of the zone today, in seconds east of UTC, for a zone that uses
    /// daylight saving time. `None` for any other zone.
    pub current_standard: Option<i32>,
}

impl Moment {
    /// The moment of a parsed date. A text with a zone name gives its own instant. A local wall
    /// time that the zone shows twice is taken in standard time.
    ///
    /// # Errors
    /// [`Error::ParseInvalidInZone`] when the zone has no period for the time, and the zone
    /// errors of the zone data.
    pub fn from_parsed(parsed: &Parsed) -> Result<Self> {
        let period = if parsed.source_zone.is_some() {
            period_at_utc(&parsed.zone, parsed.utc)?
        } else {
            let wall = epoch_from_fields(&parsed.fields)?;
            period_at_wall(&parsed.zone, wall, false)?
        }
        .ok_or(Error::ParseInvalidInZone)?;
        let utc = if parsed.source_zone.is_some() {
            parsed.utc
        } else {
            epoch_from_fields(&parsed.fields)? - i64::from(period.utoff)
        };
        Ok(Self {
            fields: parsed.fields,
            utc,
            utoff: period.utoff,
            is_dst: period.is_dst,
            abbreviation: period.abbreviation,
            current_standard: load_zone(&parsed.zone)
                .ok()
                .and_then(|data| data.footer)
                .and_then(|footer| footer_standard(&footer)),
        })
    }

    /// The offset that `%o` adds to the instant: the offset of the period without its
    /// daylight saving hour; outside daylight saving time, the standard offset of the zone today
    /// when the zone uses daylight saving time, and the offset of the period otherwise.
    fn epoch_shift(&self) -> i64 {
        if self.is_dst {
            i64::from(self.utoff) - 3600
        } else {
            self.current_standard
                .map_or(i64::from(self.utoff), i64::from)
        }
    }
}

/// The standard offset (seconds east of UTC) of a POSIX TZ text that has a daylight saving part.
fn footer_standard(footer: &str) -> Option<i32> {
    let rest = if let Some(inner) = footer.strip_prefix('<') {
        inner.split_once('>')?.1
    } else {
        footer.trim_start_matches(|c: char| c.is_ascii_alphabetic())
    };
    let end = rest.find(|c: char| c.is_ascii_alphabetic() || c == '<')?;
    let mut sign = -1;
    let mut text = &rest[..end];
    if let Some(t) = text.strip_prefix('-') {
        sign = 1;
        text = t;
    } else if let Some(t) = text.strip_prefix('+') {
        text = t;
    }
    let mut seconds = 0_i32;
    for (part, unit) in text.split(':').zip([3600, 60, 1]) {
        seconds = seconds.checked_add(part.parse::<i32>().ok()?.checked_mul(unit)?)?;
    }
    Some(sign * seconds)
}

const WEEKDAY_LETTERS: [&str; 7] = ["M", "T", "W", "Th", "F", "Sa", "S"];

fn week_rules(ctx: &Context) -> WeekRules {
    let rule = match ctx.week_one_rule() {
        SettingsRule::Jan(n) => WeekOneRule::January(n),
        SettingsRule::Dow(n) => WeekOneRule::Weekday(n),
        SettingsRule::FirstWeekday => WeekOneRule::FirstWeekday,
    };
    WeekRules::new(i64::from(ctx.first_weekday()), rule).unwrap_or_default()
}

fn offset_text(utoff: i32, colons: bool) -> String {
    let sign = if utoff < 0 { '-' } else { '+' };
    let abs = utoff.unsigned_abs();
    let (h, m, s) = (abs / 3600, abs % 3600 / 60, abs % 60);
    if colons {
        format!("{sign}{h:02}:{m:02}:{s:02}")
    } else if s == 0 {
        format!("{sign}{h:02}{m:02}")
    } else {
        format!("{sign}{h:02}{m:02}{s:02}")
    }
}

/// The week-year and week number of a local date, with the rules of `rules`.
fn week_of(rules: &WeekRules, f: &[i64; 6]) -> (i64, i64) {
    rules.week_pair(f[0], f[1], f[2]).unwrap_or((f[0], 1))
}

/// The pair for `%L` and `%U`: a Sunday belongs to the week that starts the next day when
/// weeks start on Monday.
fn sunday_week_of(rules: &WeekRules, f: &[i64; 6], iso_weekday: i64) -> (i64, i64) {
    if iso_weekday == 7 && rules.first_weekday() == 1 {
        if let Ok((y, m, d)) =
            calendar::day_number(f[0], f[1], f[2]).and_then(|n| calendar::date_of_day_number(n + 1))
        {
            return rules.week_pair(y, m, d).unwrap_or((f[0], 1));
        }
    }
    week_of(rules, f)
}

/// The count of weeks of a calendar year when weeks start on `first` (1 to 7): days before the
/// first such weekday are week 0.
fn raw_week(f: &[i64; 6], iso_weekday: i64, first: i64) -> i64 {
    let yday = calendar::day_of_year(f[0], f[1], f[2]).map_or(0, |d| i64::from(d) - 1);
    let offset = (iso_weekday - first).rem_euclid(7);
    (yday + 7 - offset).div_euclid(7)
}

/// The POSIX week number: week 0 shows the last week number of the year before, and a week 53
/// that belongs to the next week-year shows week 1.
fn posix_week(
    rules: &WeekRules,
    f: &[i64; 6],
    iso_weekday: i64,
    first: i64,
    week_year: i64,
) -> i64 {
    let n = raw_week(f, iso_weekday, first);
    if n == 0 {
        return rules.weeks_in_year(f[0] - 1).unwrap_or(52);
    }
    if n == 53 && week_year > f[0] {
        return 1;
    }
    n
}

/// The `%U` number without POSIX mode: the week count of the calendar year when the week-year
/// is the calendar year, and the week number of the week-year at a year boundary.
fn sunday_number(f: &[i64; 6], iso_weekday: i64, pair: (i64, i64)) -> i64 {
    if pair.0 != f[0] {
        return pair.1;
    }
    match raw_week(f, iso_weekday, 7) {
        n @ 1..=52 => n,
        0 => 1,
        _ => pair.1,
    }
}

fn recent(f: &[i64; 6], ctx: &Context) -> bool {
    let (Clock::Fixed(c) | Clock::Running(c)) = ctx.clock() else {
        return false;
    };
    let c = c.fields.map(i64::from);
    let shift = |months: i64| {
        let total = c[0] * 12 + (c[1] - 1) + months;
        let (y, m) = (total.div_euclid(12), total.rem_euclid(12) + 1);
        let day = c[2].min(calendar::days_in_month(y, m).map_or(28, i64::from));
        [y, m, day, c[3], c[4], c[5]]
    };
    shift(-6) <= *f && *f < shift(6)
}

struct Render<'a> {
    m: &'a Moment,
    ctx: &'a Context,
    words: &'a WordTable,
    posix: bool,
    rules: WeekRules,
    weekday: i64,
    week: (i64, i64),
    sunday_week: (i64, i64),
}

impl Render<'_> {
    fn hour12(&self) -> i64 {
        match self.m.fields[3] % 12 {
            0 => 12,
            h => h,
        }
    }

    fn am_pm(&self) -> &'static str {
<<<<<<< HEAD
        let own = self.words.extra.am_pm[usize::from(self.m.fields[3] >= 12)];
        if !own.is_empty() {
            own
        } else if self.m.fields[3] < 12 {
            "AM"
        } else {
            "PM"
=======
        self.am_pm_text(self.m.fields[3] >= 12)
    }

    fn am_pm_text(&self, pm: bool) -> &'static str {
        let extra = &self.words.extra;
        match (pm, extra.am.is_empty(), extra.pm.is_empty()) {
            (false, true, _) => "AM",
            (false, false, _) => extra.am,
            (true, _, true) => "PM",
            (true, _, false) => extra.pm,
>>>>>>> origin/dev-001
        }
    }

    fn weekday_name(&self, n: i64, short: bool) -> String {
        let Some(names) = usize::try_from(n - 1)
            .ok()
            .and_then(|i| self.words.weekdays.get(i))
        else {
            return String::new();
        };
        if short {
            names
                .short
                .first()
                .cloned()
                .unwrap_or_else(|| names.full.clone())
        } else {
            names.full.clone()
        }
    }

    fn weekday_letter(&self, n: i64) -> String {
<<<<<<< HEAD
        if self.words.extra.prefix_letters {
            return self.unique_prefix(n);
        }
=======
        let own = usize::try_from(n - 1)
            .ok()
            .and_then(|i| self.words.extra.letters.get(i))
            .filter(|t| !t.is_empty());
>>>>>>> origin/dev-001
        usize::try_from(n - 1)
            .ok()
            .and_then(|i| WEEKDAY_LETTERS.get(i))
            .map_or_else(String::new, |t| own.unwrap_or(t).to_string())
    }

    /// The shortest start of a weekday name that no other weekday name has.
    fn unique_prefix(&self, n: i64) -> String {
        let Some(own) = usize::try_from(n - 1)
            .ok()
            .and_then(|i| self.words.weekdays.get(i))
        else {
            return String::new();
        };
        let lower = |s: &str| s.to_lowercase();
        let others: Vec<String> = self
            .words
            .weekdays
            .iter()
            .filter(|w| w.full != own.full)
            .map(|w| lower(&w.full))
            .collect();
        let mut prefix = String::new();
        for c in own.full.chars() {
            prefix.push(c);
            if !others.iter().any(|o| o.starts_with(&lower(&prefix))) {
                break;
            }
        }
        prefix
    }

    fn month_name(&self, n: i64, short: bool) -> String {
        let Some(names) = usize::try_from(n - 1)
            .ok()
            .and_then(|i| self.words.months.get(i))
        else {
            return String::new();
        };
        if short {
            names
                .short
                .first()
                .cloned()
                .unwrap_or_else(|| names.full.clone())
        } else {
            names.full.clone()
        }
    }

    fn date_numeric(&self, us: bool) -> String {
        let [y, mo, d, ..] = self.m.fields;
        let (a, b) = if us { (mo, d) } else { (d, mo) };
        format!("{a:02}/{b:02}/{:02}", y % 100)
    }

    fn composite_zone(&self) -> String {
        let [y, mo, d, h, mi, s] = self.m.fields;
        format!(
            "{} {} {d:2} {h:02}:{mi:02}:{s:02} {} {y:04}",
            self.weekday_name(self.weekday, true),
            self.month_name(mo, true),
            self.m.abbreviation
        )
    }

    /// The text of one directive character, or `None` for a character that is not one.
    fn directive(&self, c: char) -> Option<String> {
        let [y, mo, d, h, mi, s] = self.m.fields;
        let yday = calendar::day_of_year(y, mo, d).map_or(1, i64::from);
        Some(match c {
            'Y' => format!("{y:04}"),
            'y' => format!("{:02}", y % 100),
            'm' => format!("{mo:02}"),
            'f' => format!("{mo:2}"),
            'b' | 'h' => self.month_name(mo, true),
            'B' => self.month_name(mo, false),
            'j' => format!("{yday:03}"),
            'd' => format!("{d:02}"),
            'e' => format!("{d:2}"),
            'v' => self.weekday_letter(self.weekday),
            'a' => self.weekday_name(self.weekday, true),
            'A' => self.weekday_name(self.weekday, false),
            'w' => self.weekday.to_string(),
            'E' => self.words.extra.ordinal.text(d),
            'H' => format!("{h:02}"),
            'k' => format!("{h:2}"),
            'i' => format!("{:2}", self.hour12()),
            'I' => format!("{:02}", self.hour12()),
            'p' => self.am_pm().to_owned(),
            'M' => format!("{mi:02}"),
            'S' => format!("{s:02}"),
            'Z' => self.m.abbreviation.clone(),
            'z' => offset_text(self.m.utoff, false),
            'N' => offset_text(self.m.utoff, true),
            's' => self.m.utc.to_string(),
            'o' => (self.m.utc + self.m.epoch_shift()).to_string(),
            'G' => format!("{:04}", self.week.0),
            'W' if self.posix => {
                format!(
                    "{:02}",
                    posix_week(&self.rules, &self.m.fields, self.weekday, 1, self.week.0)
                )
            }
            'W' => format!("{:02}", self.week.1),
            'L' => format!("{:04}", self.sunday_week.0),
            'U' if self.posix => format!(
                "{:02}",
                posix_week(
                    &self.rules,
                    &self.m.fields,
                    self.weekday,
                    7,
                    self.sunday_week.0
                )
            ),
            'U' => format!(
                "{:02}",
                sunday_number(&self.m.fields, self.weekday, self.sunday_week)
            ),
            'J' => format!("{:04}-W{:02}-{}", self.week.0, self.week.1, self.weekday),
            'c' => format!(
                "{} {} {d:2} {h:02}:{mi:02}:{s:02} {y:04}",
                self.weekday_name(self.weekday, true),
                self.month_name(mo, true)
            ),
            'C' if self.posix => format!("{:02}", y / 100),
            'u' if self.posix => self.weekday.to_string(),
            'C' | 'u' => self.composite_zone(),
            'g' if self.posix => format!("{:02}", self.week.0 % 100),
            'g' => format!(
                "{}, {d:02} {} {y:04} {h:02}:{mi:02}:{s:02} {}",
                self.weekday_name(self.weekday, true),
                self.month_name(mo, true),
                self.m.abbreviation
            ),
            'D' => self.date_numeric(true),
            'x' => self.date_numeric(self.ctx.us_order()),
            'l' if self.posix => format!("{:2}", self.hour12()),
            'l' => {
                let month = self.month_name(mo, true);
                if recent(&self.m.fields, self.ctx) {
                    format!("{month} {d:2} {h:02}:{mi:02}")
                } else {
                    format!("{month} {d:2}  {y:04}")
                }
            }
            'r' => format!("{:02}:{mi:02}:{s:02} {}", self.hour12(), self.am_pm()),
            'R' => format!("{h:02}:{mi:02}"),
            'T' | 'X' => format!("{h:02}:{mi:02}:{s:02}"),
            'V' if self.posix => format!("{:02}", self.week.1),
            'V' => format!("{mo:02}{d:02}{h:02}{mi:02}{:02}", y % 100),
            'Q' => format!("{y:04}{mo:02}{d:02}"),
            'q' => format!("{y:04}{mo:02}{d:02}{h:02}{mi:02}{s:02}"),
            'P' if self.posix => self.am_pm().to_lowercase(),
            'P' => format!("{y:04}{mo:02}{d:02}{h:02}:{mi:02}:{s:02}"),
            'O' => format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}"),
            'F' if self.posix => format!("{y:04}-{mo:02}-{d:02}"),
            'F' => format!(
                "{}, {} {d:2}, {y:04}",
                self.weekday_name(self.weekday, false),
                self.month_name(mo, false)
            ),
            'K' => format!("{y:04}-{yday:03}"),
            'n' => "\n".to_owned(),
            't' => "\t".to_owned(),
            '%' => "%".to_owned(),
            _ => return None,
        })
    }

    /// The text of a selector `X=N`, or `None` when the selector is not valid.
    fn selector(&self, body: &str) -> Option<String> {
        let (name, number) = body.split_once('=')?;
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) || number.len() > 6 {
            return None;
        }
        let n: i64 = number.parse().ok()?;
        let in_range = |max: i64| (1..=max).contains(&n).then_some(n);
        match name {
            "A" => Some(self.weekday_name(in_range(7)?, false)),
            "a" => Some(self.weekday_name(in_range(7)?, true)),
            "v" => Some(self.weekday_letter(in_range(7)?)),
            "B" => Some(self.month_name(in_range(12)?, false)),
            "b" => Some(self.month_name(in_range(12)?, true)),
<<<<<<< HEAD
            "p" => {
                let own = self.words.extra.am_pm[usize::from(in_range(2)? == 2)];
                let default = if n == 1 { "AM" } else { "PM" };
                Some(if own.is_empty() { default } else { own }.to_owned())
            }
=======
            "p" => Some(self.am_pm_text(in_range(2)? == 2).to_owned()),
>>>>>>> origin/dev-001
            "E" => Some(self.words.extra.ordinal.text(in_range(53)?)),
            _ => None,
        }
    }
}

/// Renders `pattern` for `moment`. The context gives the settings (`posixdirectives`, numeric
/// date order, week rules and the clock) and `words` gives the names.
///
/// This function never fails: a part of the pattern that is not a directive stays as it is.
pub fn render(pattern: &str, moment: &Moment, ctx: &Context, words: &WordTable) -> String {
    let [y, mo, d, ..] = moment.fields;
    let weekday = calendar::weekday(y, mo, d).map_or(1, i64::from);
    let rules = week_rules(ctx);
    let ctx_render = Render {
        m: moment,
        ctx,
        words,
        posix: ctx.get("posixdirectives").is_ok_and(|v| v == "1"),
        weekday,
        week: week_of(&rules, &moment.fields),
        sunday_week: sunday_week_of(&rules, &moment.fields, weekday),
        rules,
    };
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '%' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let Some(&c) = chars.get(i + 1) else {
            break;
        };
        if c == '<' {
            let close = chars[i + 2..].iter().position(|&x| x == '>');
            if let Some(len) = close.filter(|&len| len > 0) {
                let body: String = chars[i + 2..i + 2 + len].iter().collect();
                match ctx_render.selector(&body) {
                    Some(text) => out.push_str(&text),
                    None => out.extend(&chars[i..i + 3 + len]),
                }
                i += 3 + len;
                continue;
            }
        }
        match ctx_render.directive(c) {
            Some(text) => out.push_str(&text),
            None => out.push(c),
        }
        i += 2;
        // A zero that ends the pattern right after `%%` is a pad flag with no directive.
        if c == '%' && chars[i..] == ['0'] {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(fields: [i64; 6]) -> Moment {
        let utc = epoch_from_fields(&fields).unwrap();
        Moment {
            fields,
            utc,
            utoff: 0,
            is_dst: false,
            abbreviation: "UTC".to_owned(),
            current_standard: None,
        }
    }

    fn show(pattern: &str) -> String {
        render(
            pattern,
            &moment([2040, 2, 29, 16, 5, 9]),
            &Context::fixed(),
            &WordTable::english(),
        )
    }

    #[test]
    fn plain_directives_render() {
        assert_eq!(show("%Y-%m-%d %T"), "2040-02-29 16:05:09");
        assert_eq!(show("%E %A %<B=12>"), "29th Wednesday December");
    }

    #[test]
    fn broken_patterns_give_text_and_no_panic() {
        assert_eq!(show("%"), "");
        assert_eq!(show("%<"), "<");
        assert_eq!(show("%<A=9>"), "%<A=9>");
        assert_eq!(
            show("%<A=99999999999999999999>"),
            "%<A=99999999999999999999>"
        );
        assert_eq!(show("é%é%"), "éé");
    }

    #[test]
    fn footer_gives_standard_offset_or_nothing() {
        assert_eq!(footer_standard("EST5EDT,M3.2.0,M11.1.0"), Some(-18000));
        assert_eq!(
            footer_standard("<+1030>-10:30<+11>-11,M10.1.0,M4.1.0"),
            Some(37800)
        );
        assert_eq!(footer_standard("IST-1GMT0,M10.5.0,M3.5.0/1"), Some(3600));
        assert_eq!(footer_standard("GMT0"), None);
        assert_eq!(footer_standard(""), None);
        assert_eq!(footer_standard("<"), None);
    }

    #[test]
    fn offsets_show_seconds_only_when_present() {
        assert_eq!(offset_text(-17762, false), "-045602");
        assert_eq!(offset_text(19800, false), "+0530");
        assert_eq!(offset_text(-17762, true), "-04:56:02");
    }
}
