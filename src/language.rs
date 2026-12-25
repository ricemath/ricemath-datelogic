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
    fn new(full: &str, short: &[&str]) -> Self {
        Self {
            full: full.to_owned(),
            short: short.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn matches(&self, word: &str) -> bool {
        self.full.to_lowercase() == word || self.short.iter().any(|s| s.to_lowercase() == word)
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
    /// Words and phrases of the language with their English meaning, lowercase. A phrase of
    /// up to three words is read as a whole. The value `in|of` stands for a word that means
    /// `in` before a number and `of` before another word. See [`WordTable::to_english`].
    pub lexicon: &'static [(&'static str, &'static str)],
    /// The word that makes `last <weekday>` mean the weekday of the second last week of the
    /// year (the scenarios of Danish and Norwegian show this). Empty for no such word.
    pub last_word: &'static str,
    /// The form of the day ordinal (`%E`).
    pub ordinal: OrdinalStyle,
    /// The text for the morning and the afternoon (`%p`). Empty texts mean `AM` and `PM`.
    pub am_pm: [&'static str; 2],
    /// `%v` is the shortest start of the weekday name that no other weekday name has.
    pub prefix_letters: bool,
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

/// The form of a day-of-month ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OrdinalStyle {
    /// `1st`, `2nd`.
    #[default]
    English,
    /// The number and a period: `2.`.
    Dot,
    /// Words: `første`, `andre`.
    NorwegianWords,
    /// The number, a colon and a letter: `1:a`, `3:e`.
    SwedishColon,
}

impl OrdinalStyle {
    /// The text of a day ordinal. A number outside 1 to 31 has no word form and gives the
    /// number with a period.
    pub fn text(self, day: i64) -> String {
        const NORWEGIAN: [&str; 31] = [
            "første",
            "andre",
            "tredje",
            "fjerde",
            "femte",
            "sjette",
            "syvende",
            "åttende",
            "niende",
            "tiende",
            "ellevte",
            "tolvte",
            "trettende",
            "fjortende",
            "femtende",
            "sekstende",
            "syttende",
            "attende",
            "nittende",
            "tjuende",
            "tjueførste",
            "tjueandre",
            "tjuetredje",
            "tjuefjerde",
            "tjuefemte",
            "tjuesjette",
            "tjuesyvende",
            "tjueåttende",
            "tjueniende",
            "trettiende",
            "trettiførste",
        ];
        match self {
            Self::English => {
                let suffix = match (day % 100, day % 10) {
                    (11..=13, _) => "th",
                    (_, 1) => "st",
                    (_, 2) => "nd",
                    (_, 3) => "rd",
                    _ => "th",
                };
                format!("{day}{suffix}")
            }
            Self::Dot => format!("{day}."),
            Self::NorwegianWords => usize::try_from(day - 1)
                .ok()
                .and_then(|i| NORWEGIAN.get(i))
                .map_or_else(|| format!("{day}."), |w| (*w).to_owned()),
            Self::SwedishColon => {
                let letter = if matches!(day % 10, 1 | 2) && !matches!(day, 11 | 12) {
                    'a'
                } else {
                    'e'
                };
                format!("{day}:{letter}")
            }
        }
    }
}

/// The data of a language that has its own file: lowercase full names and CLDR abbreviations
/// (Unicode CLDR 49.1.0, `ca-gregorian.json`, formatting names, without the final period).
struct Spec {
    months: [&'static str; 12],
    month_abbreviations: [&'static str; 12],
    /// Monday first.
    days: [&'static str; 7],
    day_abbreviations: [&'static str; 7],
    day_short: [&'static str; 7],
    /// The first letter of each name is a capital letter (decision of the scenarios).
    capital: bool,
    extra: Extra,
}

fn capitalize(word: &str, capital: bool) -> String {
    let mut chars = word.chars();
    match (capital, chars.next()) {
        (true, Some(first)) => first.to_uppercase().chain(chars).collect(),
        _ => word.to_owned(),
    }
}

impl Spec {
    fn names(full: &str, others: &[&str], capital: bool) -> Names {
        let mut short: Vec<String> = Vec::new();
        let first_three: String = full.chars().take(3).collect();
        for word in std::iter::once(first_three.as_str()).chain(others.iter().copied()) {
            let word = capitalize(word.trim_end_matches('.'), capital);
            if !word.is_empty() && !short.contains(&word) {
                short.push(word);
            }
        }
        Names {
            full: capitalize(full, capital),
            short,
        }
    }

    fn into_table(self) -> Option<WordTable> {
        let c = self.capital;
        let months: Vec<Names> = (0..12)
            .map(|i| Self::names(self.months[i], &[self.month_abbreviations[i]], c))
            .collect();
        let weekdays: Vec<Names> = (0..7)
            .map(|i| {
                Self::names(
                    self.days[i],
                    &[self.day_abbreviations[i], self.day_short[i]],
                    c,
                )
            })
            .collect();
        Some(WordTable {
            months: months.try_into().ok()?,
            weekdays: weekdays.try_into().ok()?,
            extra: self.extra,
        })
    }
}

mod danish;
mod norwegian;
mod swedish;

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
            "danish" | "da" => return danish::table(),
            "norwegian" | "no" | "nb" => return norwegian::table(),
            "swedish" | "sv" => return swedish::table(),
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
<<<<<<< HEAD
            "dutch" => (
                &[
                    ("januari", "jan"),
                    ("februari", "feb"),
                    ("maart", "mrt"),
                    ("april", "apr"),
                    ("mei", "mei"),
                    ("juni", "jun"),
                    ("juli", "jul"),
                    ("augustus", "aug"),
=======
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
>>>>>>> origin/dev-001
                    ("september", "sep"),
                    ("oktober", "okt"),
                    ("november", "nov"),
                    ("december", "dec"),
                ],
                &[
<<<<<<< HEAD
                    ("maandag", "ma"),
                    ("dinsdag", "di"),
                    ("woensdag", "wo"),
                    ("donderdag", "do"),
                    ("vrijdag", "vr"),
                    ("zaterdag", "za"),
                    ("zondag", "zo"),
=======
                    ("måndag", "mån"),
                    ("tisdag", "tis"),
                    ("onsdag", "ons"),
                    ("torsdag", "tors"),
                    ("fredag", "fre"),
                    ("lördag", "lör"),
                    ("söndag", "sön"),
>>>>>>> origin/dev-001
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
        let lower = word.to_lowercase();
        let pairs = [
            (e.yesterday, "yesterday"),
            (e.today, "today"),
            (e.tomorrow, "tomorrow"),
        ];
        for (own, english) in pairs {
            if !own.is_empty() && lower == own {
                return english;
            }
        }
        word
    }

<<<<<<< HEAD
    /// Translates a phrase of this language to English words for the English phrase grammar:
    /// `3 dage siden` gives `3 days ago`. A table without a lexicon gives the text unchanged.
    /// With `names` the month and weekday names become English too (for the grammars of
    /// durations and repeating events); without it they stay, because the date parser reads
    /// them with this table.
    ///
    /// # Errors
    /// [`crate::Error::ParseUnrecognized`] for an English keyword of the grammar (`tomorrow`):
    /// a word of another language is not a word of this one.
    pub fn to_english(&self, text: &str, names: bool) -> crate::Result<String> {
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
        const DAYS: [&str; 7] = [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
            "sunday",
        ];
        let lexicon = self.extra.lexicon;
        if lexicon.is_empty() {
            return Ok(text.to_owned());
        }
        let tokens: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        if !self.extra.last_word.is_empty() && !names {
            if let [first, second] = tokens.as_slice() {
                if first == self.extra.last_word && self.weekday_of(second).is_some() {
                    return Ok(format!("last-year-week {second}"));
                }
            }
        }
        let mut out: Vec<String> = Vec::new();
        let mut i = 0;
        while i < tokens.len() {
            let mut matched = None;
            for len in (1..=3.min(tokens.len() - i)).rev() {
                let key = tokens[i..i + len].join(" ");
                if let Some((_, english)) = lexicon.iter().find(|(word, _)| *word == key) {
                    matched = Some((len, *english));
                    break;
                }
            }
            if let Some((len, english)) = matched {
                let english = if english == "in|of" {
                    let number = tokens.get(i + len).is_some_and(|n| {
                        n.chars().next().is_some_and(|c| c.is_ascii_digit())
                            || lexicon.iter().any(|(w, e)| {
                                w == n && e.chars().all(char::is_alphabetic) && is_count_word(e)
                            })
                    });
                    if number { "in" } else { "of" }
                } else {
                    english
                };
                i += len;
                if english == "every"
                    && out
                        .last()
                        .is_some_and(|w| self.weekday_of(w).is_some() || DAYS.contains(&w.as_str()))
                {
                    out.push("of".to_owned());
                }
                out.push(english.to_owned());
                continue;
            }
            let word = &tokens[i];
            i += 1;
            if let Some(n) = self.weekday_of(word).filter(|_| names) {
                out.push(DAYS[usize::try_from(n - 1).unwrap_or(0)].to_owned());
                continue;
            }
            if let Some(n) = self.month_of(word).filter(|_| names) {
                out.push(MONTHS[usize::try_from(n - 1).unwrap_or(0)].to_owned());
                continue;
            }
            let known = self.weekday_of(word).is_some() || self.month_of(word).is_some();
            let english_keyword = lexicon
                .iter()
                .any(|(_, e)| e.split(['|', ' ']).any(|k| k == word));
            if english_keyword && !known {
                return Err(crate::Error::ParseUnrecognized);
            }
            let after_every = out.last().is_some_and(|w| w == "every");
            let after_clock = out.last().is_some_and(|w| w == "at");
            let number_part = |suffix: &str| {
                word.strip_suffix(suffix)
                    .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            };
            let ordinal_suffix = match self.extra.ordinal {
                OrdinalStyle::Dot => ".",
                OrdinalStyle::SwedishColon => ":e",
                _ => "\u{0}",
            };
            if after_every
                && let Some(n) = number_part(ordinal_suffix).and_then(|n| n.parse::<i64>().ok())
            {
                out.push(OrdinalStyle::English.text(n));
            } else if after_clock
                && word.len() == 5
                && word.as_bytes().get(2) == Some(&b'.')
                && word
                    .chars()
                    .enumerate()
                    .all(|(k, c)| k == 2 || c.is_ascii_digit())
            {
                out.push(word.replace('.', ":"));
            } else {
                out.push(word.clone());
            }
        }
        Ok(out.join(" "))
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
/// language. English, Danish, Norwegian and Swedish have their own ordinal text; another language keeps
/// the English text.
///
/// # Errors
/// [`crate::Error::SetInvalidArguments`] for a day outside 1 to 31.
pub fn day_ordinal(language: &str, day: i64) -> crate::Result<String> {
    if !(1..=31).contains(&day) {
        return Err(crate::Error::SetInvalidArguments);
    }
    let style =
        WordTable::for_language(language).map_or(OrdinalStyle::English, |t| t.extra.ordinal);
    Ok(style.text(day))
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

fn is_count_word(english: &str) -> bool {
    matches!(
        english,
        "one"
            | "two"
            | "three"
            | "four"
            | "five"
            | "six"
            | "seven"
            | "eight"
            | "nine"
            | "ten"
            | "thirty"
    )
}
