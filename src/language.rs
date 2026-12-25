//! Words of the supported languages.
//!
//! A [`WordTable`] is plain data: the names of the twelve months and the seven weekdays, each
//! with a full form and a list of short forms. Another language fills the same structure.
//! The English table comes from the Unicode CLDR 49.1.0 (`data/cldr-49.1.0/en/ca-gregorian.json`,
//! formatting names, wide and abbreviated).

mod polish;
mod russian;
mod turkish;

/// The lower-case text without the accents and special letters that an ASCII text cannot
/// carry, so that `sroda` finds `środa` (the scenarios for the ASCII encoding).
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ś' | 'ş' => 's',
            'ç' | 'ć' | 'č' => 'c',
            'ı' | 'î' | 'í' | 'ì' => 'i',
            'ğ' => 'g',
            'ö' | 'ó' | 'ô' | 'ò' => 'o',
            'ü' | 'ú' | 'û' | 'ù' => 'u',
            'ł' => 'l',
            'ż' | 'ź' | 'ž' => 'z',
            'ą' | 'ä' | 'á' | 'à' | 'â' => 'a',
            'ę' | 'é' | 'è' | 'ê' | 'ë' => 'e',
            'ń' | 'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// The names of one month or one weekday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// The full name.
    pub full: String,
    /// The short forms, without a final period.
    pub short: Vec<String>,
}

impl Names {
    fn new(full: &str, short: &[&str]) -> Self {
        Self {
            full: full.to_owned(),
            short: short.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn matches(&self, word: &str) -> bool {
        let word = fold(word);
        fold(&self.full) == word || self.short.iter().any(|s| fold(s) == word)
    }
}

mod dutch;
mod finnish;
mod german;

/// The month and weekday names of one language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WordTable {
    /// January to December.
    pub months: [Names; 12],
    /// Monday to Sunday (ISO weekday numbers 1 to 7).
    pub weekdays: [Names; 7],
    /// Day words, noon and midnight, the clock separator letter and the word before a clock
    /// time. An empty text means that the language has none.
    pub extra: Extra,
}

/// The words of a language that are neither months nor weekdays. Sources: Unicode CLDR 49.1.0,
/// `dateFields.json` (relative days) and `ca-gregorian.json` (day periods); `Mittag` and the
/// Swedish `kl` come from the scenarios.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Extra {
    /// The word for the day before today.
    pub yesterday: &'static str,
    /// The word for today.
    pub today: &'static str,
    /// The word for the day after today.
    pub tomorrow: &'static str,
    /// The word for 12:00.
    pub noon: &'static str,
    /// The letter between hours and minutes, as in `16h30`.
    pub hour_mark: &'static str,
    /// The word before a clock time, as in `kl 16:30`.
    pub clock_prefix: &'static str,
    /// A day number can end with a period, as in `1. März`.
    pub ordinal_dot: bool,
<<<<<<< HEAD
    /// A letter that can follow the year, as in `2040 г.`. Empty: none.
    pub year_mark: &'static str,
    /// The letters of the weekdays for `%v`, Monday first. Empty texts: the English letters.
    pub weekday_letters: [&'static str; 7],
    /// The names of the months by themselves (`%<B=N>`), January first. Empty texts: the
    /// month names of the table.
    pub months_alone: [&'static str; 12],
    /// The words for before and after noon. Empty texts: `AM` and `PM`.
    pub am: &'static str,
    /// The word for after noon.
    pub pm: &'static str,
    /// How a day number is written (`%E`).
    pub ordinal: OrdinalStyle,
    /// The word for the day after tomorrow. Empty: none.
    pub day_after_tomorrow: &'static str,
    /// The word for the day before yesterday. Empty: none.
    pub day_before_yesterday: &'static str,
    /// Words (one or more, separated by a space) with the English words that the parser reads
    /// for them. An empty English text drops the word. Used for dates, durations and frequencies.
    pub words: &'static [(&'static str, &'static str)],
    /// Words that only a date or time phrase reads (`o 17:45`), checked before `words`.
    pub date_words: &'static [(&'static str, &'static str)],
    /// A unit word that, after an hour number, also names the afternoon (Russian `3 дня`).
    pub pm_unit: &'static str,
}

/// The kind of phrase that [`WordTable::to_english`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phrase {
    /// A date or time of day.
    Date,
    /// A duration.
    Duration,
    /// A repeating event.
    Frequency,
}

/// How a language writes a day number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OrdinalStyle {
    /// `1st`, `2nd`.
    #[default]
    English,
    /// `1.`
    Period,
    /// `1`
    Plain,
    /// `bir`, `iki` (Turkish number words up to 31).
    TurkishWords,
=======
    /// The text of `%p` before noon; empty means `AM`.
    pub am: &'static str,
    /// The text of `%p` from noon; empty means `PM`.
    pub pm: &'static str,
    /// The text of `%v` for Monday to Sunday; empty strings mean the English letters.
    pub letters: [&'static str; 7],
    /// The form of the day ordinal (`%E`).
    pub ordinal: OrdinalStyle,
    /// Word pairs (own word, English word) for phrases, see [`WordTable::to_english`].
    pub phrases: &'static [(&'static str, &'static str)],
    /// The own word before a number that makes a time in the past (German `vor`).
    pub ago_before: &'static str,
}

/// The form of the ordinal of a day number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OrdinalStyle {
    /// `1st`, `2nd`, `3rd`, `4th`.
    #[default]
    English,
    /// The number and a period: `1.`.
    Period,
    /// `1ste`, `2de`, `8ste`, `20ste`.
    Dutch,
}

impl OrdinalStyle {
    /// The ordinal text of a number.
    pub fn text(self, n: i64) -> String {
        let suffix = match self {
            Self::Period => ".",
            Self::Dutch => {
                if n == 1 || n == 8 || n >= 20 {
                    "ste"
                } else {
                    "de"
                }
            }
            Self::English => match (n % 100, n % 10) {
                (11..=13, _) => "th",
                (_, 1) => "st",
                (_, 2) => "nd",
                (_, 3) => "rd",
                _ => "th",
            },
        };
        format!("{n}{suffix}")
    }
>>>>>>> origin/dev-001
}

impl WordTable {
    /// The English table.
    pub fn english() -> Self {
        let month = |full, short| Names::new(full, &[short]);
        Self {
            months: [
                month("January", "Jan"),
                month("February", "Feb"),
                month("March", "Mar"),
                month("April", "Apr"),
                month("May", "May"),
                month("June", "Jun"),
                month("July", "Jul"),
                month("August", "Aug"),
                Names::new("September", &["Sep", "Sept"]),
                month("October", "Oct"),
                month("November", "Nov"),
                month("December", "Dec"),
            ],
            weekdays: [
                month("Monday", "Mon"),
                month("Tuesday", "Tue"),
                month("Wednesday", "Wed"),
                month("Thursday", "Thu"),
                month("Friday", "Fri"),
                month("Saturday", "Sat"),
                month("Sunday", "Sun"),
            ],
            extra: Extra::default(),
        }
    }

    /// The table of the selected language. A language that is not available keeps the English
    /// names (decision: the scenario for Hungarian shows this).
    pub fn selected(name: &str) -> Self {
        Self::for_language(name).unwrap_or_else(Self::english)
    }

    /// The table of a language, by its English name (`French`, `German`, `Spanish`), ignoring
    /// letter case. Names come from the Unicode CLDR 49.1.0, `ca-gregorian.json` of the language
    /// (formatting names, wide and abbreviated, without the final period). `None` for another
    /// language.
    pub fn for_language(name: &str) -> Option<Self> {
        type Pairs<'a> = &'a [(&'a str, &'a str)];
        let (months, weekdays): (Pairs, Pairs) = match name.to_lowercase().as_str() {
            "english" | "en" | "en_us" | "en-us" => return Some(Self::english()),
<<<<<<< HEAD
            "polish" => return Some(polish::table()),
            "russian" => return Some(russian::table()),
            "turkish" => return Some(turkish::table()),
=======
            "dutch" => return Some(dutch::table()),
            "german" => return Some(german::table()),
            "finnish" => return Some(finnish::table()),
>>>>>>> origin/dev-001
            "french" => (
                &[
                    ("janvier", "janv"),
                    ("février", "févr"),
                    ("mars", "mars"),
                    ("avril", "avr"),
                    ("mai", "mai"),
                    ("juin", "juin"),
                    ("juillet", "juil"),
                    ("août", "août"),
                    ("septembre", "sept"),
                    ("octobre", "oct"),
                    ("novembre", "nov"),
                    ("décembre", "déc"),
                ],
                &[
                    ("lundi", "lun"),
                    ("mardi", "mar"),
                    ("mercredi", "mer"),
                    ("jeudi", "jeu"),
                    ("vendredi", "ven"),
                    ("samedi", "sam"),
                    ("dimanche", "dim"),
                ],
            ),
            "spanish" => (
                &[
                    ("enero", "ene"),
                    ("febrero", "feb"),
                    ("marzo", "mar"),
                    ("abril", "abr"),
                    ("mayo", "may"),
                    ("junio", "jun"),
                    ("julio", "jul"),
                    ("agosto", "ago"),
                    ("septiembre", "sept"),
                    ("octubre", "oct"),
                    ("noviembre", "nov"),
                    ("diciembre", "dic"),
                ],
                &[
                    ("lunes", "lun"),
                    ("martes", "mar"),
                    ("miércoles", "mié"),
                    ("jueves", "jue"),
                    ("viernes", "vie"),
                    ("sábado", "sáb"),
                    ("domingo", "dom"),
                ],
            ),
            "swedish" => (
                &[
                    ("januari", "jan"),
                    ("februari", "feb"),
                    ("mars", "mars"),
                    ("april", "apr"),
                    ("maj", "maj"),
                    ("juni", "juni"),
                    ("juli", "juli"),
                    ("augusti", "aug"),
                    ("september", "sep"),
                    ("oktober", "okt"),
                    ("november", "nov"),
                    ("december", "dec"),
                ],
                &[
                    ("måndag", "mån"),
                    ("tisdag", "tis"),
                    ("onsdag", "ons"),
                    ("torsdag", "tors"),
                    ("fredag", "fre"),
                    ("lördag", "lör"),
                    ("söndag", "sön"),
                ],
            ),
            _ => return None,
        };
        let names = |list: &[(&str, &str)]| -> Vec<Names> {
            list.iter()
                .map(|(full, short)| Names::new(full, &[short]))
                .collect()
        };
        let extra = match name.to_lowercase().as_str() {
            "french" => Extra {
                yesterday: "hier",
                today: "aujourd’hui",
                tomorrow: "demain",
                noon: "midi",
                hour_mark: "h",
                clock_prefix: "",
                ordinal_dot: false,
<<<<<<< HEAD
                year_mark: "",
                ..Extra::default()
            },
            "german" => Extra {
                yesterday: "gestern",
                today: "heute",
                tomorrow: "morgen",
                noon: "mittag",
                ordinal_dot: true,
                ..Extra::default()
            },
            "dutch" => Extra {
                yesterday: "gisteren",
                today: "vandaag",
                tomorrow: "morgen",
                hour_mark: "u",
=======
>>>>>>> origin/dev-001
                ..Extra::default()
            },
            "swedish" => Extra {
                clock_prefix: "kl",
                ..Extra::default()
            },
            _ => Extra::default(),
        };
        Some(Self {
            months: names(months).try_into().ok()?,
            weekdays: names(weekdays).try_into().ok()?,
            extra,
        })
    }

    /// The French table (see [`Self::for_language`]).
    pub fn french() -> Self {
        Self::for_language("french").unwrap_or_else(Self::english)
    }

    /// The English word for a day word of this language (`demain` gives `tomorrow`), or the
    /// word itself.
    pub fn relative_day<'a>(&self, word: &'a str) -> &'a str {
        let e = &self.extra;
        let lower = fold(word);
        let has_own = !e.tomorrow.is_empty();
        if has_own
            && matches!(
                lower.as_str(),
                "yesterday" | "today" | "tomorrow" | "overmorrow" | "ereyesterday"
            )
        {
            // The English day words are not words of this language.
            return "";
        }
        let pairs = [
            (e.day_before_yesterday, "ereyesterday"),
            (e.day_after_tomorrow, "overmorrow"),
            (e.yesterday, "yesterday"),
            (e.today, "today"),
            (e.tomorrow, "tomorrow"),
        ];
        for (own, english) in pairs {
            if !own.is_empty() && lower == fold(own) {
                return english;
            }
        }
        word
    }

<<<<<<< HEAD
    /// The words of a phrase in this language as English words, which the parsers read. A
    /// language without a word list keeps the words. Month, weekday and day words stay as they
    /// are; the parsers know them.
    pub fn to_english(&self, tokens: &[String], phrase: Phrase) -> Vec<String> {
        let e = &self.extra;
        if e.words.is_empty() && e.date_words.is_empty() {
            return tokens.to_vec();
        }
        let is_number =
            |t: &str| !t.is_empty() && t.len() <= 3 && t.bytes().all(|b| b.is_ascii_digit());
        let tables: &[&[(&str, &str)]] = if phrase == Phrase::Date {
            &[e.date_words, e.words]
        } else {
            &[e.words]
        };
        let folded: Vec<String> = tokens.iter().map(|t| fold(t)).collect();
        let mut out: Vec<String> = Vec::new();
        let mut afternoon: Option<String> = None;
        let mut i = 0;
        'next: while i < tokens.len() {
            for table in tables {
                for (native, english) in table.iter() {
                    let parts: Vec<String> = native.split(' ').map(fold).collect();
                    let end = i + parts.len();
                    if end <= tokens.len() && folded[i..end] == parts[..] {
                        let hour = out.last().filter(|p| is_number(p)).cloned();
                        if phrase == Phrase::Date
                            && !e.pm_unit.is_empty()
                            && fold(e.pm_unit) == parts.join(" ")
                        {
                            afternoon = hour
                                .filter(|h| h.parse::<i64>().is_ok_and(|n| (1..=12).contains(&n)));
                        }
                        out.extend(english.split_whitespace().map(str::to_owned));
                        i = end;
                        continue 'next;
                    }
                }
            }
            let token = &tokens[i];
            let bare = token.strip_suffix('.').filter(|d| is_number(d));
            out.push(bare.unwrap_or(token).to_owned());
            i += 1;
        }
        if out.len() > 1 && out[0] == "ago" {
            out.remove(0);
            out.push("ago".to_owned());
        }
        if out.len() > 1 && out[0] == "next" && is_number(&out[1]) {
            out[0] = "in".to_owned();
        }
        if out.len() > 2
            && out[0] == "last"
            && self.weekday_of(&out[1]).is_some()
            && (self.month_of(&out[2]).is_some() || matches!(out[2].as_str(), "every" | "each"))
        {
            out.insert(2, "of".to_owned());
        }
        if phrase == Phrase::Frequency {
            const DAYS: [&str; 7] = [
                "monday",
                "tuesday",
                "wednesday",
                "thursday",
                "friday",
                "saturday",
                "sunday",
            ];
            const MONTHS: [&str; 12] = [
                "january",
                "february",
                "march",
                "april",
                "may",
                "june",
                "july",
                "august",
                "september",
                "october",
                "november",
                "december",
            ];
            for token in &mut out {
                if token == "in" {
                    "of".clone_into(token);
                } else if let Some(day) = self
                    .weekday_of(token)
                    .and_then(|d| DAYS.get(usize::try_from(d - 1).ok()?))
                {
                    (*day).clone_into(token);
                } else if let Some(month) = self
                    .month_of(token)
                    .and_then(|m| MONTHS.get(usize::try_from(m - 1).ok()?))
                {
                    (*month).clone_into(token);
                }
            }
        }
        if let Some(hour) = afternoon {
            out.push(hour);
            out.push("pm".to_owned());
        }
        out
    }

    /// A day number (1 to 53) written as this language writes it; a number that the style
    /// cannot write gets the plain digits.
    pub fn ordinal(&self, n: i64) -> String {
        match self.extra.ordinal {
            OrdinalStyle::English => english_ordinal(n),
            OrdinalStyle::Period => polish::ordinal(n),
            OrdinalStyle::Plain => russian::ordinal(n),
            OrdinalStyle::TurkishWords => turkish::ordinal(n).unwrap_or_else(|| n.to_string()),
        }
=======
    /// A phrase of this language written as English words, ready for the English parsers.
    /// Own month and weekday names, day words, units, number words and connectors become the
    /// English ones. A word that this table does not know stays as it is, so that the English
    /// parser rejects the phrase. A phrase with the own word `ago_before` first (German `vor 3
    /// Tagen`) gets the word `ago` at the end.
    pub fn to_english(&self, phrase: &str) -> String {
        let english = Self::english();
        let mut out: Vec<String> = Vec::new();
        let mut ago = false;
        for (position, word) in phrase.split_whitespace().enumerate() {
            let lower = word.to_lowercase();
            if position == 0 && !self.extra.ago_before.is_empty() && lower == self.extra.ago_before
            {
                ago = true;
                continue;
            }
            out.push(self.word_to_english(&english, word, &lower));
        }
        if ago {
            out.push("ago".to_owned());
        }
        // A language without a word for `of` (Finnish `viimeinen perjantai joka kuukausi`):
        // a weekday after a count word and before a month or `every` gets `of`.
        let is_weekday = |w: &str| english.weekday_of(w).is_some();
        let mut i = 1;
        while i + 1 < out.len() {
            if is_weekday(&out[i])
                && (english.month_of(&out[i + 1]).is_some() || out[i + 1] == "every")
            {
                out.insert(i + 1, "of".to_owned());
                i += 1;
            }
            i += 1;
        }
        out.join(" ")
    }

    fn word_to_english(&self, english: &Self, word: &str, lower: &str) -> String {
        let trimmed = lower.trim_end_matches('.');
        if let Some((_, to)) = self
            .extra
            .phrases
            .iter()
            .find(|(own, _)| *own == lower || *own == trimmed)
        {
            return (*to).to_owned();
        }
        let day = self.relative_day(lower);
        if day != lower {
            return day.to_owned();
        }
        if let Some(n) = self.month_of(trimmed) {
            if let Some(names) = usize::try_from(n - 1)
                .ok()
                .and_then(|i| english.months.get(i))
            {
                return names.full.to_lowercase();
            }
        }
        if let Some(n) = self.weekday_of(trimmed) {
            if let Some(names) = usize::try_from(n - 1)
                .ok()
                .and_then(|i| english.weekdays.get(i))
            {
                return names.full.to_lowercase();
            }
        }
        // A number with an ordinal ending (`3de`, `3.`) becomes `3rd`.
        let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
        let rest = &trimmed[digits.len()..];
        if !digits.is_empty() && matches!(rest, "de" | "ste" | "") && lower.len() > digits.len() {
            if let Ok(n) = digits.parse::<i64>() {
                return OrdinalStyle::English.text(n);
            }
        }
        // A clock time with a point (`17.45`) becomes `17:45`.
        if let Some((h, m)) = lower.split_once('.') {
            if !h.is_empty()
                && m.len() == 2
                && h.chars().all(|c| c.is_ascii_digit())
                && m.chars().all(|c| c.is_ascii_digit())
            {
                return format!("{h}:{m}");
            }
        }
        word.to_owned()
>>>>>>> origin/dev-001
    }

    /// The month number (1 to 12) of a word, ignoring letter case, or `None`.
    pub fn month_of(&self, word: &str) -> Option<i64> {
        let word = word.to_lowercase();
        let index = self.months.iter().position(|names| names.matches(&word))?;
        i64::try_from(index + 1).ok()
    }

    /// The ISO weekday number (1 Monday to 7 Sunday) of a word, ignoring letter case, or `None`.
    pub fn weekday_of(&self, word: &str) -> Option<i64> {
        let word = word.to_lowercase();
        let index = self
            .weekdays
            .iter()
            .position(|names| names.matches(&word))?;
        i64::try_from(index + 1).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_become_english_words_and_bad_input_never_panics() {
        let words = |t: &str| t.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let polish = WordTable::selected("Polish");
        assert_eq!(
            polish.to_english(&words("za 3 dni"), Phrase::Date),
            words("in 3 days")
        );
        let russian = WordTable::selected("Russian");
        assert_eq!(
            russian.to_english(&words("назад на 5 дней"), Phrase::Duration),
            words("5 days ago")
        );
        assert_eq!(
            russian.to_english(&words("вперед на 3 дня"), Phrase::Date),
            words("in 3 days 3 pm")
        );
        let turkish = WordTable::selected("Turkish");
        assert_eq!(
            turkish.to_english(&words("gelecek 2 hafta"), Phrase::Date),
            words("in 2 week")
        );
        assert!(turkish.to_english(&[], Phrase::Frequency).is_empty());
        let odd = words("ago ago . .. 99999 дня на");
        for table in [polish, russian, turkish, WordTable::english()] {
            for phrase in [Phrase::Date, Phrase::Duration, Phrase::Frequency] {
                let _ = table.to_english(&odd, phrase);
            }
        }
    }

    #[test]
    fn english_words_give_numbers() {
        let table = WordTable::english();
        assert_eq!(table.month_of("feb"), Some(2));
        assert_eq!(table.month_of("DECEMBER"), Some(12));
        assert_eq!(table.month_of("Febr"), None);
        assert_eq!(table.month_of(""), None);
        assert_eq!(table.weekday_of("Sun"), Some(7));
        assert_eq!(table.weekday_of("monday"), Some(1));
        assert_eq!(table.weekday_of("Mond"), None);
    }

    #[test]
    fn french_words_give_numbers() {
        let table = WordTable::french();
        assert_eq!(table.month_of("février"), Some(2));
        assert_eq!(table.month_of("FÉVR"), Some(2));
        assert_eq!(table.month_of("february"), None);
        assert_eq!(table.weekday_of("dimanche"), Some(7));
        assert_eq!(table.weekday_of(""), None);
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;

    #[test]
    fn day_words_map_to_english() {
        let table = WordTable::for_language("French").unwrap_or_else(WordTable::english);
        assert_eq!(table.relative_day("Demain"), "tomorrow");
        assert_eq!(table.relative_day("hier"), "yesterday");
        assert_eq!(table.relative_day("lundi"), "lundi");
        assert_eq!(WordTable::english().relative_day("demain"), "demain");
    }

    #[test]
    fn dutch_and_swedish_months() {
        let dutch = WordTable::for_language("dutch");
        assert_eq!(dutch.and_then(|t| t.month_of("mrt")), Some(3));
        let swedish = WordTable::for_language("Swedish");
        assert_eq!(swedish.and_then(|t| t.weekday_of("söndag")), Some(7));
    }
}

/// The text of a day of the month with its ordinal suffix, for example `22nd`, in the selected
/// language. English has suffixes, Polish a final period, Russian the plain number and Turkish number words; a language that is not available
/// keeps the English text.
///
/// # Errors
/// [`crate::Error::SetInvalidArguments`] for a day outside 1 to 31.
pub fn day_ordinal(language: &str, day: i64) -> crate::Result<String> {
    if !(1..=31).contains(&day) {
        return Err(crate::Error::SetInvalidArguments);
    }
<<<<<<< HEAD
    Ok(WordTable::selected(language).ordinal(day))
}

/// The English day number with its suffix.
pub fn english_ordinal(day: i64) -> String {
    let suffix = match (day % 100, day % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{day}{suffix}")
=======
    let style =
        WordTable::for_language(language).map_or(OrdinalStyle::English, |t| t.extra.ordinal);
    Ok(style.text(day))
>>>>>>> origin/dev-001
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn a_language_that_is_not_available_keeps_english_names() {
        assert_eq!(WordTable::selected("Hungarian"), WordTable::english());
        assert_eq!(WordTable::selected("en_us"), WordTable::english());
        assert_eq!(WordTable::selected(""), WordTable::english());
    }

    #[test]
    fn day_ordinals_have_the_english_suffixes_and_bad_days_are_errors() {
        let got: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 31]
            .iter()
            .map(|d| day_ordinal("English", *d).unwrap())
            .collect();
        assert_eq!(
            got,
            [
                "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd", "31st"
            ]
        );
        for bad in [0, -1, 32, i64::MAX, i64::MIN] {
            assert!(day_ordinal("English", bad).is_err());
        }
    }
}

#[cfg(test)]
mod dl45_tests {
    use super::*;

    #[test]
    fn polish_russian_turkish_day_ordinals_and_errors() {
        assert_eq!(day_ordinal("Polish", 31).unwrap(), "31.");
        assert_eq!(day_ordinal("Russian", 7).unwrap(), "7");
        assert_eq!(day_ordinal("Turkish", 21).unwrap(), "yirmi bir");
        for lang in ["Polish", "Russian", "Turkish"] {
            for bad in [0, 32, i64::MIN, i64::MAX] {
                assert!(day_ordinal(lang, bad).is_err());
            }
        }
    }

    #[test]
    fn the_three_tables_find_month_and_weekday_words() {
        assert_eq!(WordTable::selected("Polish").month_of("lutego"), Some(2));
        assert_eq!(WordTable::selected("Polish").weekday_of("środa"), Some(3));
        assert_eq!(WordTable::selected("Russian").month_of("февраля"), Some(2));
        assert_eq!(WordTable::selected("Russian").weekday_of("среда"), Some(3));
        assert_eq!(WordTable::selected("Turkish").month_of("şubat"), Some(2));
        assert_eq!(
            WordTable::selected("Turkish").weekday_of("çarşamba"),
            Some(3)
        );
    }
}
