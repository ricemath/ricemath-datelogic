//! Words of the supported languages.
//!
//! A [`WordTable`] is plain data: the names of the twelve months and the seven weekdays, each
//! with a full form and a list of short forms. Another language fills the same structure.
//! The English table comes from the Unicode CLDR 49.1.0 (`data/cldr-49.1.0/en/ca-gregorian.json`,
//! formatting names, wide and abbreviated).

/// The names of one month or one weekday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    /// The full name.
    pub full: String,
    /// The short forms, without a final period.
    pub short: Vec<String>,
}

impl Names {
    pub(crate) fn new(full: &str, short: &[&str]) -> Self {
        Self {
            full: full.to_owned(),
            short: short.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn matches(&self, word: &str) -> bool {
        let folded = fold(word);
        fold(&self.full) == folded || self.short.iter().any(|s| fold(s) == folded)
    }
}

<<<<<<< HEAD
mod catalan;
mod french;
mod italian;

/// The ending style of the day ordinals of a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Ordinal {
    /// `1st`, `2nd`, `3rd`, `4th`.
    #[default]
    English,
    /// `1er`, `2e`.
    French,
    /// `1o`.
    Italian,
    /// `1er`, `2n`, `3r`, `4t`, `5è`.
    Catalan,
}
=======
mod dutch;
mod finnish;
mod german;
>>>>>>> 1c0cffaaeb8e3c1a71e3bc2b8724d840df841f5e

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
    /// The ending of the day ordinals.
    pub ordinal: Ordinal,
    /// The letters of the weekdays for `%v`, Monday first. The first one empty: English letters.
    pub letters: [&'static str; 7],
    /// The texts of `%p` for before noon and after noon. The first one empty: `AM` and `PM`.
    pub periods: [&'static str; 2],
    /// Words and phrases of the language with their English words, matched without accents
    /// and letter case. Used by [`WordTable::to_english`].
    pub phrases: &'static [(&'static str, &'static str)],
    /// Word orders that differ from English, on the English words (`$1`: one word).
    pub orders: &'static [(&'static str, &'static str)],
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
>>>>>>> 1c0cffaaeb8e3c1a71e3bc2b8724d840df841f5e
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
            "french" => return Some(french::table()),
            "catalan" => return Some(catalan::table()),
            "italian" => return Some(italian::table()),
            "german" => (
                &[
                    ("Januar", "Jan"),
                    ("Februar", "Feb"),
                    ("März", "März"),
                    ("April", "Apr"),
                    ("Mai", "Mai"),
                    ("Juni", "Juni"),
                    ("Juli", "Juli"),
                    ("August", "Aug"),
                    ("September", "Sept"),
                    ("Oktober", "Okt"),
                    ("November", "Nov"),
                    ("Dezember", "Dez"),
                ],
                &[
                    ("Montag", "Mo"),
                    ("Dienstag", "Di"),
                    ("Mittwoch", "Mi"),
                    ("Donnerstag", "Do"),
                    ("Freitag", "Fr"),
                    ("Samstag", "Sa"),
                    ("Sonntag", "So"),
=======
            "dutch" => return Some(dutch::table()),
            "german" => return Some(german::table()),
            "finnish" => return Some(finnish::table()),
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
>>>>>>> 1c0cffaaeb8e3c1a71e3bc2b8724d840df841f5e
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
<<<<<<< HEAD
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
            "french" => Extra {
                yesterday: "hier",
                today: "aujourd’hui",
                tomorrow: "demain",
                noon: "midi",
                hour_mark: "h",
                clock_prefix: "",
                ordinal_dot: false,
>>>>>>> 1c0cffaaeb8e3c1a71e3bc2b8724d840df841f5e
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
        french::table()
    }

    /// The English word for a day word of this language (`demain` gives `tomorrow`), or the
    /// word itself.
    pub fn relative_day<'a>(&self, word: &'a str) -> &'a str {
        let e = &self.extra;
        let lower = fold(word);
        let pairs = [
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
    /// The text of a day number with its ending, for example `22nd` or `1er`.
    pub fn ordinal(&self, n: i64) -> String {
        let suffix = match self.extra.ordinal {
            Ordinal::English => match (n % 100, n % 10) {
                (11..=13, _) => "th",
                (_, 1) => "st",
                (_, 2) => "nd",
                (_, 3) => "rd",
                _ => "th",
            },
            Ordinal::French => {
                if n == 1 {
                    "er"
                } else {
                    "e"
                }
            }
            Ordinal::Italian => "o",
            Ordinal::Catalan => match n {
                1 => "er",
                2 => "n",
                3 => "r",
                4 => "t",
                _ => "è",
            },
        };
        format!("{n}{suffix}")
    }

    /// The letter text of a weekday (1 Monday to 7 Sunday) for `%v`, or `None` for English.
    pub fn weekday_letter(&self, weekday: i64) -> Option<&'static str> {
        let index = usize::try_from(weekday - 1).ok()?;
        self.extra
            .letters
            .get(index)
            .copied()
            .filter(|l| !l.is_empty())
    }

    /// The text of `%p` for the time before noon (`false`) or after it (`true`).
    pub fn period(&self, after_noon: bool) -> &'static str {
        let own = self.extra.periods[usize::from(after_noon)];
        if !own.is_empty() {
            own
        } else if after_noon {
            "PM"
        } else {
            "AM"
        }
    }

    /// The text rewritten with English words, for a language that has phrase words. A language
    /// without them gives the text itself. `None`: the text has an English key word that this
    /// language does not have.
    pub fn to_english(&self, text: &str) -> Option<String> {
        let e = &self.extra;
        if e.phrases.is_empty() {
            return Some(text.to_owned());
        }
        let tokens: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        let first = rewrite(&tokens, e.phrases);
        for word in &tokens {
            let folded = fold(word);
            if FOREIGN.contains(&folded.as_str())
                && !e.phrases.iter().any(|(own, _)| fold(own) == folded)
            {
                return None;
            }
        }
        let mut second = rewrite(&first, e.orders);
        // `every 3 days` is `every 3rd day` in English.
        if let [every, count, unit] = second.as_mut_slice() {
            let single = unit.strip_suffix('s').map(str::to_owned);
            if every == "every" && !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()) {
                if let (Some(single), Ok(n)) = (single, count.parse::<i64>()) {
                    *count = WordTable::english().ordinal(n);
                    *unit = single;
                }
            }
        }
        Some(second.join(" "))
    }

    /// The text with the month and weekday names of this language changed to English names.
    pub fn english_names(&self, text: &str) -> String {
        let english = Self::english();
        text.split_whitespace()
            .map(|word| {
                if let Some(i) = self
                    .weekday_of(word)
                    .and_then(|n| usize::try_from(n - 1).ok())
                {
                    english.weekdays[i].full.clone()
                } else if let Some(i) = self
                    .month_of(word)
                    .and_then(|n| usize::try_from(n - 1).ok())
                {
                    english.months[i].full.clone()
                } else {
                    word.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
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
>>>>>>> 1c0cffaaeb8e3c1a71e3bc2b8724d840df841f5e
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

/// English key words that a language with phrase words must not accept as its own.
const FOREIGN: &[&str] = &[
    "tomorrow",
    "yesterday",
    "today",
    "overmorrow",
    "ereyesterday",
    "ago",
    "last",
    "next",
    "noon",
    "midnight",
    "every",
    "now",
    "in",
    "at",
    "from",
];

/// The word without letter case, accents and typographic apostrophes.
pub(crate) fn fold(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            '’' => '\'',
            other => other,
        })
        .collect()
}

/// Applies the rules, first match first, from left to right. A rule has words that are
/// compared folded; `$1` and `$2` in the first part match any word, and the second part
/// gives them back.
fn rewrite(tokens: &[String], rules: &[(&str, &str)]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(tokens.len());
    let mut i = 0;
    'next: while i < tokens.len() {
        for (from, to) in rules {
            let pattern: Vec<&str> = from.split(' ').collect();
            if i + pattern.len() > tokens.len() {
                continue;
            }
            let mut captured: [&str; 2] = ["", ""];
            let mut ok = true;
            for (k, part) in pattern.iter().enumerate() {
                let token = &tokens[i + k];
                match *part {
                    "$1" => captured[0] = token,
                    "$2" => captured[1] = token,
                    _ => {
                        if fold(part) != fold(token) {
                            ok = false;
                            break;
                        }
                    }
                }
            }
            if ok {
                for word in to.split(' ') {
                    out.push(match word {
                        "$1" => captured[0].to_owned(),
                        "$2" => captured[1].to_owned(),
                        other => other.to_owned(),
                    });
                }
                i += pattern.len();
                continue 'next;
            }
        }
        out.push(tokens[i].clone());
        i += 1;
    }
    out
}

/// The text of a day of the month with its ordinal suffix, for example `22nd`, in the selected
/// language. A language that is not available keeps the English text.
///
/// # Errors
/// [`crate::Error::SetInvalidArguments`] for a day outside 1 to 31.
pub fn day_ordinal(language: &str, day: i64) -> crate::Result<String> {
    if !(1..=31).contains(&day) {
        return Err(crate::Error::SetInvalidArguments);
    }
<<<<<<< HEAD
    Ok(WordTable::selected(language).ordinal(day))
=======
    let style =
        WordTable::for_language(language).map_or(OrdinalStyle::English, |t| t.extra.ordinal);
    Ok(style.text(day))
>>>>>>> 1c0cffaaeb8e3c1a71e3bc2b8724d840df841f5e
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
