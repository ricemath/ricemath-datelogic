//! Words of the supported languages.
//!
//! A [`WordTable`] is plain data: the names of the twelve months and the seven weekdays, each
//! with a full form and a list of short forms. Another language fills the same structure.
//! The English table comes from the Unicode CLDR 49.1.0 (`data/cldr-49.1.0/en/ca-gregorian.json`,
//! formatting names, wide and abbreviated). The tables of Portuguese, Romanian and Spanish are in
//! their own files in `src/language/`.

mod portuguese;
mod romanian;
mod spanish;
mod vocab;

pub use vocab::{PhraseKind, Vocab};

mod polish;
mod russian;
mod turkish;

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

mod catalan;
mod dutch;
mod finnish;
mod french;
mod german;
mod italian;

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

/// A switch that does not count in the comparison of two word tables: a table of the default
/// English equals a table of the named English.
#[derive(Clone, Copy, Debug, Default)]
pub struct DayPhrases(pub bool);

impl PartialEq for DayPhrases {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for DayPhrases {}

/// The words of a language that are neither months nor weekdays. Sources: Unicode CLDR 49.1.0,
/// `dateFields.json` (relative days) and `ca-gregorian.json` (day periods); `Mittag` and the
/// Swedish `kl` come from the scenarios.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Extra {
    /// The English phrases `day after tomorrow` and `day before yesterday` are read. Set only
    /// when the language is named in the configuration.
    pub day_phrases: DayPhrases,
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
    /// A letter that can follow the year, as in `2040 г.`. Empty: none.
    pub year_mark: &'static str,
    /// The names of the months by themselves (`%<B=N>`), January first. Empty texts: the
    /// month names of the table.
    pub months_alone: [&'static str; 12],
    /// Words and phrases of the language with their English meaning, lowercase. A phrase of
    /// up to three words is read as a whole. The value `in|of` stands for a word that means
    /// `in` before a number and `of` before another word. See [`WordTable::to_english`].
    pub lexicon: &'static [(&'static str, &'static str)],
    /// `%v` is the shortest start of the weekday name that no other weekday name has.
    pub prefix_letters: bool,
    /// The letter forms of the weekdays, Monday first (`%v`). `None`: use `letters`.
    pub weekday_letters: Option<&'static [&'static str; 7]>,
    /// The phrase words of the language. `None`: phrases are not translated by a vocabulary.
    pub vocab: Option<&'static Vocab>,
    /// The words for before and after noon. Empty texts: `AM` and `PM`.
    pub am: &'static str,
    /// The word for after noon.
    pub pm: &'static str,
    /// The text of `%v` for Monday to Sunday; empty strings mean the English letters.
    pub letters: [&'static str; 7],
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
    /// The phrases are rewritten as English by [`WordTable::phrases_to_english`].
    pub rewrite: bool,
    /// Word orders that differ from English, on the English words (`$1`: one word). A language
    /// with orders is rewritten by [`WordTable::phrases_to_english`].
    pub orders: &'static [(&'static str, &'static str)],
    /// Word pairs (own word, English word) for phrases, see [`WordTable::to_english_phrase`].
    pub phrases: &'static [(&'static str, &'static str)],
    /// The word after an hour (German `Uhr`): `17 Uhr 06` is 17:06, `5:06 Uhr` is 5:06.
    pub hour_word: &'static str,
    /// The own word before a number that makes a time in the past (German `vor`).
    pub ago_before: &'static str,
    /// Letters that can follow a day number in a date phrase (Dutch `1e oktober`). Empty: none.
    pub day_suffixes: &'static [&'static str],
    /// A repeating event with `every` is read only when it names a weekday (Turkish).
    pub every_needs_weekday: bool,
    /// The own hour word after which a period separates hours and minutes (`godz. 17.06`).
    pub period_hour_word: &'static str,
    /// English `am` and `pm` are not words of the language: a text with them is refused.
    pub refuse_english_ampm: bool,
    /// The native wording is read (text sessions): the lists below come first.
    pub native: bool,
    /// Date words that only the native wording reads.
    pub native_date_words: &'static [(&'static str, &'static str)],
    /// Words that only the native wording reads.
    pub native_words: &'static [(&'static str, &'static str)],
    /// Words that mean `now` only when they are the whole text (Italian `ora`, which is also
    /// the word for `hour`).
    pub alone: &'static [(&'static str, &'static str)],
    /// The English day period words `am` and `pm` are not words of this language.
    pub refuse_ampm: bool,
    /// Marks that can follow a day number (`1°`, `1er`); the phrase reads the number alone.
    pub ordinal_marks: &'static [&'static str],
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
    /// `1er`, `2e`.
    French,
    /// `1o`.
    Italian,
    /// `1er`, `2n`, `3r`, `4t`, `5è`.
    Catalan,
    /// The number and a period: `1.`.
    Period,
    /// `1ste`, `2de`, `8ste`, `20ste`.
    Dutch,
    /// The plain number: `1`.
    Plain,
    /// Turkish number words up to 31 (`bir`, `iki`).
    TurkishWords,
    /// The text before and after the number (`5º`, `a 5-a`).
    Marks(&'static str, &'static str),
}

impl OrdinalStyle {
    /// The text of a day ordinal. A number outside 1 to 31 has no word form and gives the
    /// number with a period.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#ordinalstyle-text` (constants).
    /// - Sources: none needed; see the method section.
    /// - Gap: constants from the CLDR files of the 16 languages; locator not recorded yet; method section describes the code only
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
            Self::Marks(before, after) => format!("{before}{day}{after}"),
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
            Self::Period => polish::ordinal(day),
            Self::Plain => russian::ordinal(day),
            Self::TurkishWords => turkish::ordinal(day).unwrap_or_else(|| day.to_string()),
            Self::French => format!("{day}{}", if day == 1 { "er" } else { "e" }),
            Self::Italian => format!("{day}o"),
            Self::Catalan => format!(
                "{day}{}",
                match day {
                    1 => "er",
                    2 => "n",
                    3 => "r",
                    4 => "t",
                    _ => "è",
                }
            ),
            Self::Dutch => {
                let suffix = if day == 1 || day == 8 || day >= 20 {
                    "ste"
                } else {
                    "de"
                };
                format!("{day}{suffix}")
            }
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-english` (constants).
    /// - Sources: none needed; see the method section.
    /// - Gap: constants from the CLDR files of the 16 languages; locator not recorded yet; method section describes the code only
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-selected` (definition).
    /// - Sources: none needed; see the method section.
    pub fn selected(name: &str) -> Self {
        Self::for_language(name).unwrap_or_else(Self::english)
    }

    /// The table of a language, by its English name (`French`, `German`, `Spanish`), ignoring
    /// letter case. Names come from the Unicode CLDR 49.1.0, `ca-gregorian.json` of the language
    /// (formatting names, wide and abbreviated, without the final period). `None` for another
    /// language.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-for_language` (constants).
    /// - Sources: none needed; see the method section.
    /// - Gap: constants from the CLDR files of the 16 languages; locator not recorded yet; method section describes the code only
    pub fn for_language(name: &str) -> Option<Self> {
        let key = name.to_lowercase().replace('-', "_");
        match key.as_str() {
            "english" | "en" | "en_us" | "en_gb" => Some(Self::english()),
            "danish" | "dansk" | "da" | "da_dk" => danish::table(),
            "norwegian" | "norsk" | "no" | "nb" | "nb_no" | "no_no" => norwegian::table(),
            "swedish" | "svenska" | "sv" | "sv_se" => swedish::table(),
            "polish" | "polski" | "pl" | "pl_pl" => Some(polish::table()),
            "russian" | "ru" | "ru_ru" => Some(russian::table()),
            "turkish" | "tr" | "tr_tr" => Some(turkish::table()),
            "spanish" | "es" | "es_es" => Some(spanish::table()),
            "portuguese" | "pt" | "pt_pt" | "pt_br" => Some(portuguese::table()),
            "romanian" | "ro" | "ro_ro" => Some(romanian::table()),
            "dutch" | "nederlands" | "nl" | "nl_nl" => Some(dutch::table()),
            "german" | "deutsch" | "de" | "de_de" => Some(german::table()),
            "finnish" | "suomi" | "fi" | "fi_fi" => Some(finnish::table()),
            "french" | "fr" | "fr_fr" => Some(french::table()),
            "catalan" | "ca" | "ca_es" => Some(catalan::table()),
            "italian" | "it" | "it_it" => Some(italian::table()),
            _ => None,
        }
    }

    /// The French table (see [`Self::for_language`]).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-french` (definition).
    /// - Sources: none needed; see the method section.
    pub fn french() -> Self {
        french::table()
    }

    /// The English word for a day word of this language (`demain` gives `tomorrow`), or the
    /// word itself.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-relative_day` (definition).
    /// - Sources: none needed; see the method section.
    pub fn relative_day<'a>(&self, word: &'a str) -> &'a str {
        let e = &self.extra;
        let lower = fold(word);
        let has_own = !e.tomorrow.is_empty() && !e.rewrite && e.lexicon.is_empty();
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
        if let Some(vocab) = e.vocab {
            for (own, english) in vocab.words {
                if *own == lower && ["yesterday", "today", "tomorrow"].contains(english) {
                    return english;
                }
            }
        }
        word
    }

    /// Translates a phrase of this language to English words for the English phrase grammar:
    /// `3 dage siden` gives `3 days ago`. A table without a lexicon translates by [`Self::to_english_phrase`]; the English table gives the text unchanged.
    /// With `names` the month and weekday names become English too (for the grammars of
    /// durations and repeating events); without it they stay, because the date parser reads
    /// them with this table.
    ///
    /// # Errors
    /// [`crate::Error::ParseUnrecognized`] for an English keyword of the grammar (`tomorrow`):
    /// a word of another language is not a word of this one.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-to_english` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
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
        if self.extra.rewrite {
            let english = self
                .phrases_to_english(text)
                .ok_or(crate::Error::ParseUnrecognized)?;
            return Ok(if names {
                self.english_names(&english)
            } else {
                english
            });
        }
        let lexicon = self.extra.lexicon;
        if lexicon.is_empty() {
            return Ok(if self == &Self::english() {
                text.to_owned()
            } else {
                self.to_english_phrase(text)
            });
        }
        let tokens: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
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
                // An empty English text drops the word (`den`, `for`).
                if !english.is_empty() {
                    out.push(english.to_owned());
                }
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
                // `hver 3. dag` is read in text sessions only (native wording).
                OrdinalStyle::NorwegianWords if self.extra.native => ".",
                OrdinalStyle::SwedishColon => ":e",
                _ => "\u{0}",
            };
            if after_every
                && let Some(n) = number_part(ordinal_suffix).and_then(|n| n.parse::<i64>().ok())
            {
                out.push(OrdinalStyle::English.text(n));
            } else if self.extra.ordinal == OrdinalStyle::SwedishColon
                && let Some(n) = number_part(":a").or_else(|| number_part(":e"))
            {
                // `1:a`, `2:a`, `3:e`: the day number with the Swedish ordinal mark.
                out.push(n.to_owned());
            } else if after_clock
                && word.len() <= 2
                && !word.is_empty()
                && word.chars().all(|c| c.is_ascii_digit())
            {
                // `klokken 12`: an hour with no minutes is the full hour.
                out.push(format!("{word}:00"));
            } else if after_clock
                && self.extra.ordinal != OrdinalStyle::NorwegianWords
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
    }

    /// The text rewritten with English words, for a language that has phrase words. A language
    /// without them gives the text itself. A language without orders gives the text itself. `None`: the text has an English key word that this
    /// language does not have.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-phrases_to_english` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn phrases_to_english(&self, text: &str) -> Option<String> {
        let e = &self.extra;
        if !e.rewrite {
            return Some(text.to_owned());
        }
        let text = compose_marks(text);
        let mut tokens: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        // `17 h 06` and `17 h` are the clock readings `17h06` and `17h`.
        let mark = e.hour_mark;
        if !mark.is_empty() {
            let is_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
            let mut at = 0;
            while at + 1 < tokens.len() {
                if is_digits(&tokens[at]) && tokens[at + 1].to_lowercase() == mark {
                    let minutes = tokens
                        .get(at + 2)
                        .filter(|t| t.len() == 2 && is_digits(t))
                        .cloned();
                    let joined =
                        format!("{}{}{}", tokens[at], mark, minutes.as_deref().unwrap_or(""));
                    tokens.drain(at..at + 2 + usize::from(minutes.is_some()));
                    tokens.insert(at, joined);
                }
                at += 1;
            }
        }
        if let [only] = tokens.as_slice() {
            if let Some((_, english)) = e.alone.iter().find(|(own, _)| fold(own) == fold(only)) {
                return Some((*english).to_owned());
            }
        }
        // An elided article or preposition (`d'octobre`, `l'any`) is a word of its own.
        tokens = tokens
            .into_iter()
            .flat_map(|token| {
                let mut chars = token.chars();
                match (chars.next(), chars.next()) {
                    (Some('d' | 'l' | 'D' | 'L'), Some('\'' | '’'))
                        if token.chars().count() > 2 =>
                    {
                        let rest: String = token.chars().skip(2).collect();
                        vec![format!("{}'", &token[..1]), rest]
                    }
                    _ => vec![token],
                }
            })
            .collect();
        // A mark after a day number (`1°`, `1er`) is dropped before a month name or a linking
        // word; before a weekday it makes a counted weekday and the phrase list reads it.
        for at in 0..tokens.len() {
            let next = tokens.get(at + 1).map(String::as_str);
            let before_month = next.is_some_and(|n| {
                self.month_of(n).is_some()
                    || e.phrases
                        .iter()
                        .any(|(own, english)| *english == "of" && fold(own) == fold(n))
            });
            if !before_month {
                continue;
            }
            for mark in e.ordinal_marks {
                if let Some(number) = tokens[at].strip_suffix(mark) {
                    if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) {
                        tokens[at] = number.to_owned();
                        break;
                    }
                }
            }
        }
        let first = rewrite(&tokens, e.phrases);
        for (at, word) in tokens.iter().enumerate() {
            let folded = fold(word);
            // `31 ago 2041`: a month name after a day number.
            let month_after_number = at > 0
                && !tokens[at - 1].is_empty()
                && tokens[at - 1].bytes().all(|b| b.is_ascii_digit())
                && self.month_of(word).is_some();
            let english_ampm = e.refuse_ampm && matches!(folded.as_str(), "am" | "pm");
            if (FOREIGN.contains(&folded.as_str()) || english_ampm)
                && !month_after_number
                && !e.phrases.iter().any(|(own, _)| fold(own) == folded)
            {
                return None;
            }
        }
        let mut second = rewrite(&first, e.orders);
        // `5h06 am`: the hour mark before a day period is the colon of the English reading.
        if !e.hour_mark.is_empty() {
            for at in 0..second.len().saturating_sub(1) {
                if matches!(second[at + 1].as_str(), "am" | "pm") {
                    if let Some((hours, minutes)) = second[at].split_once(e.hour_mark) {
                        if !hours.is_empty()
                            && hours.bytes().all(|b| b.is_ascii_digit())
                            && minutes.bytes().all(|b| b.is_ascii_digit())
                            && minutes.len() <= 2
                        {
                            let minutes = if minutes.is_empty() { "00" } else { minutes };
                            second[at] = format!("{hours}:{minutes}");
                        }
                    }
                }
            }
        }
        // The linking word of a written date (`31 de gener de 2041`) has no meaning.
        let is_day =
            |t: &str| !t.is_empty() && t.len() <= 2 && t.bytes().all(|b| b.is_ascii_digit());
        let is_year = |t: &str| t.len() == 4 && t.bytes().all(|b| b.is_ascii_digit());
        let mut at = 1;
        while at + 1 < second.len() {
            let link = second[at] == "of"
                && ((is_day(&second[at - 1]) && self.month_of(&second[at + 1]).is_some())
                    || (self.month_of(&second[at - 1]).is_some() && is_year(&second[at + 1])));
            if link {
                second.remove(at);
            } else {
                at += 1;
            }
        }
        // `every 3 days` is `every 3rd day` in English.
        if let [every, count, unit] = second.as_mut_slice() {
            let single = unit.strip_suffix('s').map(str::to_owned);
            if every == "every" && !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()) {
                if let (Some(single), Ok(n)) = (single, count.parse::<i64>()) {
                    *count = OrdinalStyle::English.text(n);
                    *unit = single;
                }
            }
        }
        Some(second.join(" "))
    }

    /// The text with the month and weekday names of this language changed to English names.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-english_names` (definition).
    /// - Sources: none needed; see the method section.
    pub fn english_names(&self, text: &str) -> String {
        let english = Self::english();
        let words: Vec<&str> = text.split_whitespace().collect();
        words
            .iter()
            .enumerate()
            .map(|(at, word)| {
                let word = *word;
                // A day number before the word makes it a month (`31 mar`, `31 ago`).
                let after_number = at > 0
                    && !words[at - 1].is_empty()
                    && words[at - 1].bytes().all(|b| b.is_ascii_digit());
                let month_first = after_number
                    && self
                        .month_of(word)
                        .and_then(|n| usize::try_from(n - 1).ok())
                        .is_some();
                if month_first {
                    let i = self
                        .month_of(word)
                        .and_then(|n| usize::try_from(n - 1).ok())
                        .unwrap_or(0);
                    english.months[i].full.clone()
                } else if FOREIGN.contains(&fold(word).as_str()) {
                    word.to_owned()
                } else if let Some(i) = self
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
    }

    /// The words of a phrase in this language as English words, which the parsers read. A
    /// language without a word list keeps the words. Month, weekday and day words stay as they
    /// are; the parsers know them.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-words_to_english` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn words_to_english(&self, tokens: &[String], phrase: Phrase) -> Vec<String> {
        let e = &self.extra;
        if e.words.is_empty() && e.date_words.is_empty() && e.native_words.is_empty() {
            return tokens.to_vec();
        }
        let is_number =
            |t: &str| !t.is_empty() && t.len() <= 3 && t.bytes().all(|b| b.is_ascii_digit());
        let tables: &[&[(&str, &str)]] = match (phrase == Phrase::Date, e.native) {
            (true, true) => &[e.native_date_words, e.date_words, e.native_words, e.words],
            (true, false) => &[e.date_words, e.words],
            (false, true) => &[e.native_words, e.words],
            (false, false) => &[e.words],
        };
        let mut tokens: Vec<String> = tokens.to_vec();
        if phrase == Phrase::Date {
            tokens = self.clock_words(tokens);
        }
        let tokens = tokens.as_slice();
        let folded: Vec<String> = tokens.iter().map(|t| fold(t)).collect();
        if e.refuse_english_ampm
            && phrase == Phrase::Date
            && folded.iter().any(|t| matches!(t.as_str(), "am" | "pm"))
        {
            return vec!["unrecognized".to_owned(), "word".to_owned()];
        }
        let mut period_at: Option<usize> = None;
        let mut out: Vec<String> = Vec::new();
        let mut afternoon: Option<String> = None;
        let mut i = 0;
        'next: while i < tokens.len() {
            for table in tables {
                for (native, english) in table.iter() {
                    let parts: Vec<String> = native.split(' ').map(fold).collect();
                    let end = i + parts.len();
                    if end <= tokens.len() && folded[i..end] == parts[..] {
                        // `saat` after a count is a unit; a dropped word only ends a text.
                        let table_is_date = phrase == Phrase::Date
                            && (std::ptr::eq(*table, e.date_words)
                                || std::ptr::eq(*table, e.native_date_words));
                        if table_is_date
                            && ((*english == "at" && out.last().is_some_and(|p| is_number(p)))
                                || (english.is_empty() && end != tokens.len()))
                        {
                            continue;
                        }
                        // `5:06 дня` is the afternoon.
                        if phrase == Phrase::Date
                            && !e.pm_unit.is_empty()
                            && fold(e.pm_unit) == parts.join(" ")
                            && end == tokens.len()
                            && out.last().is_some_and(|p| p.contains(':'))
                        {
                            out.push("pm".to_owned());
                            i = end;
                            continue 'next;
                        }
                        let hour = out.last().filter(|p| is_number(p)).cloned();
                        // A number is an hour only after `at`: `3 дня позже` is a duration.
                        let after_at = out.len() >= 2 && out[out.len() - 2] == "at";
                        if phrase == Phrase::Date
                            && !e.pm_unit.is_empty()
                            && fold(e.pm_unit) == parts.join(" ")
                            && after_at
                        {
                            afternoon = hour
                                .filter(|h| h.parse::<i64>().is_ok_and(|n| (1..=12).contains(&n)));
                        }
                        out.extend(english.split_whitespace().map(str::to_owned));
                        if !e.period_hour_word.is_empty()
                            && fold(e.period_hour_word) == parts.join(" ")
                        {
                            period_at = Some(out.len());
                        }
                        i = end;
                        continue 'next;
                    }
                }
            }
            let token = &tokens[i];
            // The ordinal mark of a day number (`1-е`).
            let token = match token.split_once('-') {
                Some((d, mark)) if is_number(d) && matches!(mark, "е" | "й" | "го") => d,
                _ => token.as_str(),
            };
            let bare = token.strip_suffix('.').filter(|d| is_number(d));
            if let Some(day) = self.day_without_suffix(token) {
                out.push(day);
                i += 1;
                continue;
            }
            out.push(bare.unwrap_or(token).to_owned());
            i += 1;
        }
        // A unit with no number before `ago` counts one (`год назад`).
        if out.len() == 2
            && out[1] == "ago"
            && matches!(
                out[0].as_str(),
                "year" | "month" | "week" | "day" | "hour" | "minute" | "second"
            )
        {
            out.insert(0, "1".to_owned());
        }
        // After the hour word of the language, a period separates hours and minutes.
        if let Some(at) = period_at {
            if let Some(item) = out.get_mut(at) {
                let parts: Vec<&str> = item.split('.').collect();
                if (2..=3).contains(&parts.len())
                    && parts.iter().all(|p| {
                        (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit())
                    })
                {
                    *item = parts.join(":");
                }
            }
        }
        // `at 17 hours`: the hour word after the hour is dropped.
        if phrase == Phrase::Date
            && out.len() >= 3
            && out[out.len() - 3] == "at"
            && is_number(&out[out.len() - 2])
            && out[out.len() - 1] == "hours"
        {
            out.pop();
            let at = out.len() - 1;
            out[at] = format!("{}:00", out[at]);
        }
        // A day period before the time (`sabah 5:06`) goes after it.
        if phrase == Phrase::Date {
            for i in 0..out.len().saturating_sub(1) {
                if matches!(out[i].as_str(), "am" | "pm")
                    && out[i + 1].contains(':')
                    && (i == 0 || out[i - 1] != "at")
                {
                    out.swap(i, i + 1);
                    break;
                }
            }
        }
        if out.len() > 1 && out[0] == "ago" {
            out.remove(0);
            out.push("ago".to_owned());
        }
        if out.len() > 1 && out[0] == "next" && is_number(&out[1]) {
            out[0] = "in".to_owned();
        }
        if out.len() > 2
            && matches!(
                out[0].as_str(),
                "last" | "first" | "second" | "third" | "fourth" | "fifth"
            )
            && self.weekday_of(&out[1]).is_some()
            && (self.month_of(&out[2]).is_some() || matches!(out[2].as_str(), "every" | "each"))
        {
            out.insert(2, "of".to_owned());
        }
        if phrase == Phrase::Frequency
            && e.every_needs_weekday
            && out.iter().any(|t| t == "every")
            && !out.iter().any(|t| self.weekday_of(t).is_some())
        {
            return Vec::new();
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
        if phrase == Phrase::Frequency {
            // `every third day` is `every 3 days`; `last day every month` is `last day of every
            // month`.
            const ORDINALS: [&str; 10] = [
                "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
                "ninth", "tenth",
            ];
            if let [every, count, unit] = out.as_mut_slice() {
                if every == "every" && !unit.ends_with('s') {
                    if let Some(n) = ORDINALS.iter().position(|o| o == count) {
                        *count = (n + 1).to_string();
                        unit.push('s');
                    }
                }
            }
            if out.len() >= 4 && out[0] == "last" && out[2] == "every" && out[1] == "day" {
                out.insert(2, "of".to_owned());
            }
        }
        if let Some(hour) = afternoon {
            out.push(hour);
            out.push("pm".to_owned());
        }
        out
    }

    /// The clock words of a date phrase as clock texts: `17 Uhr 06` and `17.06 Uhr` are `17:06`,
    /// `17 Uhr` is `17:00`, and the word is dropped after a clock text. The English words `am` and
    /// `pm` are refused (as `?`) when the language has its own words for them.
    fn clock_words(&self, tokens: Vec<String>) -> Vec<String> {
        let e = &self.extra;
        let own_day_parts = (!e.am.is_empty() && !e.am.eq_ignore_ascii_case("am"))
            || (!e.pm.is_empty() && !e.pm.eq_ignore_ascii_case("pm"));
        let digits =
            |t: &str| !t.is_empty() && t.len() <= 2 && t.bytes().all(|b| b.is_ascii_digit());
        let mut out: Vec<String> = Vec::with_capacity(tokens.len());
        let mut i = 0;
        while i < tokens.len() {
            let token = &tokens[i];
            let lower = token.to_lowercase();
            if own_day_parts && matches!(lower.as_str(), "am" | "pm") {
                out.push("?".to_owned());
            } else if !e.hour_word.is_empty()
                && lower == e.hour_word
                && !self.is_length_of_time(&tokens, i)
            {
                let clock = out.last().cloned();
                match clock {
                    Some(c) if c.contains(':') => {}
                    Some(c)
                        if c.split_once('.')
                            .is_some_and(|(h, m)| digits(h) && digits(m)) =>
                    {
                        out.pop();
                        out.push(c.replacen('.', ":", 1));
                    }
                    Some(c) if digits(&c) => {
                        out.pop();
                        match tokens.get(i + 1) {
                            Some(m) if digits(m) && m.len() == 2 => {
                                out.push(format!("{c}:{m}"));
                                i += 1;
                            }
                            _ => out.push(format!("{c}:00")),
                        }
                    }
                    _ => out.push("?".to_owned()),
                }
            } else if !e.clock_prefix.is_empty()
                && i > 0
                && self.is_clock_prefix(&tokens[i - 1])
                && token
                    .split_once('.')
                    .is_some_and(|(h, m)| digits(h) && digits(m) && m.len() == 2)
            {
                out.push(token.replacen('.', ":", 1));
            } else if let Some(day) = self.day_without_suffix(token) {
                out.push(day);
            } else {
                out.push(token.clone());
            }
            i += 1;
        }
        out
    }

    /// The word is the own word for `at` before a clock time (Finnish `klo`, `kello`).
    fn is_clock_prefix(&self, token: &str) -> bool {
        let folded = fold(token);
        folded == fold(self.extra.clock_prefix)
            || self
                .extra
                .words
                .iter()
                .any(|(own, english)| *english == "at" && fold(own) == folded)
    }

    /// A day number with one of the day suffixes of the language (`1e`) as the bare number.
    fn day_without_suffix(&self, token: &str) -> Option<String> {
        let lower = token.to_lowercase();
        let digits_end = lower.bytes().take_while(u8::is_ascii_digit).count();
        let (number, suffix) = lower.split_at(digits_end);
        (!number.is_empty() && number.len() <= 2 && self.extra.day_suffixes.contains(&suffix))
            .then(|| number.to_owned())
    }

    /// The hour word at `index` follows or precedes a word of a length of time (`5 uur geleden`,
    /// `over 5 uur`): it names hours, not a clock time.
    fn is_length_of_time(&self, tokens: &[String], index: usize) -> bool {
        let english_of = |token: &str| {
            let folded = fold(token);
            self.extra
                .words
                .iter()
                .find(|(own, _)| fold(own) == folded)
                .map(|(_, english)| *english)
        };
        let before = index
            .checked_sub(2)
            .and_then(|i| tokens.get(i))
            .and_then(|t| english_of(t));
        let after = tokens.get(index + 1).and_then(|t| english_of(t));
        matches!(before, Some("in" | "from now")) || matches!(after, Some("ago" | "from now"))
    }

    /// A day number (1 to 53) written as this language writes it.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-ordinal` (definition).
    /// - Sources: none needed; see the method section.
    pub fn ordinal(&self, n: i64) -> String {
        self.extra.ordinal.text(n)
    }

    /// A phrase of this language written as English words, ready for the English parsers.
    /// Own month and weekday names, day words, units, number words and connectors become the
    /// English ones. A word that this table does not know stays as it is, so that the English
    /// parser rejects the phrase. A phrase with the own word `ago_before` first (German `vor 3
    /// Tagen`) gets the word `ago` at the end.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-to_english_phrase` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn to_english_phrase(&self, phrase: &str) -> String {
        if self.extra.rewrite {
            return self
                .phrases_to_english(phrase)
                .map_or_else(|| "?".to_owned(), |english| self.english_names(&english));
        }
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
                return english_ordinal(n);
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
    }

    /// The month number (1 to 12) of a word, ignoring letter case, or `None`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-month_of` (definition).
    /// - Sources: none needed; see the method section.
    pub fn month_of(&self, word: &str) -> Option<i64> {
        let word = word.to_lowercase();
        let index = self.months.iter().position(|names| names.matches(&word))?;
        i64::try_from(index + 1).ok()
    }

    /// The ISO weekday number (1 Monday to 7 Sunday) of a word, ignoring letter case, or `None`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-weekday_of` (definition).
    /// - Sources: none needed; see the method section.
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
    fn a_combining_mark_composes_with_its_letter_and_odd_input_stays() {
        assert_eq!(compose_marks("e\u{301}"), "é");
        assert_eq!(compose_marks("x\u{301}"), "x\u{301}");
        assert_eq!(compose_marks("\u{301}"), "\u{301}");
        assert_eq!(compose_marks(""), "");
        assert_eq!(fold("S\u{327}ubat"), fold("şubat"));
    }

    #[test]
    fn a_text_with_english_am_or_pm_is_refused_in_russian_and_turkish() {
        let words = |t: &str| t.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        for name in ["Russian", "Turkish"] {
            let table = WordTable::selected(name);
            let out = table.words_to_english(&words("5:06 pm"), Phrase::Date);
            assert_ne!(out, words("5:06 pm"), "{name}");
        }
    }

    #[test]
    fn phrases_become_english_words_and_bad_input_never_panics() {
        let words = |t: &str| t.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let polish = WordTable::selected("Polish");
        assert_eq!(
            polish.words_to_english(&words("za 3 dni"), Phrase::Date),
            words("in 3 days")
        );
        let russian = WordTable::selected("Russian");
        assert_eq!(
            russian.words_to_english(&words("назад на 5 дней"), Phrase::Duration),
            words("5 days ago")
        );
        assert_eq!(
            russian.words_to_english(&words("вперед на 3 дня"), Phrase::Date),
            words("in 3 days")
        );
        let turkish = WordTable::selected("Turkish");
        assert_eq!(
            turkish.words_to_english(&words("gelecek 2 hafta"), Phrase::Date),
            words("in 2 week")
        );
        assert!(turkish.words_to_english(&[], Phrase::Frequency).is_empty());
        let odd = words("ago ago . .. 99999 дня на");
        for table in [polish, russian, turkish, WordTable::english()] {
            for phrase in [Phrase::Date, Phrase::Duration, Phrase::Frequency] {
                let _ = table.words_to_english(&odd, phrase);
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

/// Letter, combining mark and the composed letter (canonical equivalence of the letters of the
/// supported languages).
const COMPOSED: [(char, char, char); 239] = [
    ('a', '\u{0300}', 'à'),
    ('a', '\u{0301}', 'á'),
    ('a', '\u{0302}', 'â'),
    ('a', '\u{0303}', 'ã'),
    ('a', '\u{0306}', 'ă'),
    ('a', '\u{0307}', 'ȧ'),
    ('a', '\u{0308}', 'ä'),
    ('a', '\u{0328}', 'ą'),
    ('a', '\u{030c}', 'ǎ'),
    ('b', '\u{0307}', 'ḃ'),
    ('c', '\u{0301}', 'ć'),
    ('c', '\u{0302}', 'ĉ'),
    ('c', '\u{0307}', 'ċ'),
    ('c', '\u{0327}', 'ç'),
    ('c', '\u{030c}', 'č'),
    ('d', '\u{0307}', 'ḋ'),
    ('d', '\u{0327}', 'ḑ'),
    ('d', '\u{030c}', 'ď'),
    ('e', '\u{0300}', 'è'),
    ('e', '\u{0301}', 'é'),
    ('e', '\u{0302}', 'ê'),
    ('e', '\u{0303}', 'ẽ'),
    ('e', '\u{0306}', 'ĕ'),
    ('e', '\u{0307}', 'ė'),
    ('e', '\u{0308}', 'ë'),
    ('e', '\u{0327}', 'ȩ'),
    ('e', '\u{0328}', 'ę'),
    ('e', '\u{030c}', 'ě'),
    ('f', '\u{0307}', 'ḟ'),
    ('g', '\u{0301}', 'ǵ'),
    ('g', '\u{0302}', 'ĝ'),
    ('g', '\u{0306}', 'ğ'),
    ('g', '\u{0307}', 'ġ'),
    ('g', '\u{0327}', 'ģ'),
    ('g', '\u{030c}', 'ǧ'),
    ('h', '\u{0302}', 'ĥ'),
    ('h', '\u{0307}', 'ḣ'),
    ('h', '\u{0308}', 'ḧ'),
    ('h', '\u{0327}', 'ḩ'),
    ('h', '\u{030c}', 'ȟ'),
    ('i', '\u{0300}', 'ì'),
    ('i', '\u{0301}', 'í'),
    ('i', '\u{0302}', 'î'),
    ('i', '\u{0303}', 'ĩ'),
    ('i', '\u{0306}', 'ĭ'),
    ('i', '\u{0308}', 'ï'),
    ('i', '\u{0328}', 'į'),
    ('i', '\u{030c}', 'ǐ'),
    ('j', '\u{0302}', 'ĵ'),
    ('j', '\u{030c}', 'ǰ'),
    ('k', '\u{0301}', 'ḱ'),
    ('k', '\u{0327}', 'ķ'),
    ('k', '\u{030c}', 'ǩ'),
    ('l', '\u{0301}', 'ĺ'),
    ('l', '\u{0327}', 'ļ'),
    ('l', '\u{030c}', 'ľ'),
    ('m', '\u{0301}', 'ḿ'),
    ('m', '\u{0307}', 'ṁ'),
    ('n', '\u{0300}', 'ǹ'),
    ('n', '\u{0301}', 'ń'),
    ('n', '\u{0303}', 'ñ'),
    ('n', '\u{0307}', 'ṅ'),
    ('n', '\u{0327}', 'ņ'),
    ('n', '\u{030c}', 'ň'),
    ('o', '\u{0300}', 'ò'),
    ('o', '\u{0301}', 'ó'),
    ('o', '\u{0302}', 'ô'),
    ('o', '\u{0303}', 'õ'),
    ('o', '\u{0306}', 'ŏ'),
    ('o', '\u{0307}', 'ȯ'),
    ('o', '\u{0308}', 'ö'),
    ('o', '\u{0328}', 'ǫ'),
    ('o', '\u{030c}', 'ǒ'),
    ('p', '\u{0301}', 'ṕ'),
    ('p', '\u{0307}', 'ṗ'),
    ('r', '\u{0301}', 'ŕ'),
    ('r', '\u{0307}', 'ṙ'),
    ('r', '\u{0327}', 'ŗ'),
    ('r', '\u{030c}', 'ř'),
    ('s', '\u{0301}', 'ś'),
    ('s', '\u{0302}', 'ŝ'),
    ('s', '\u{0307}', 'ṡ'),
    ('s', '\u{0327}', 'ş'),
    ('s', '\u{030c}', 'š'),
    ('t', '\u{0307}', 'ṫ'),
    ('t', '\u{0308}', 'ẗ'),
    ('t', '\u{0327}', 'ţ'),
    ('t', '\u{030c}', 'ť'),
    ('u', '\u{0300}', 'ù'),
    ('u', '\u{0301}', 'ú'),
    ('u', '\u{0302}', 'û'),
    ('u', '\u{0303}', 'ũ'),
    ('u', '\u{0306}', 'ŭ'),
    ('u', '\u{0308}', 'ü'),
    ('u', '\u{0328}', 'ų'),
    ('u', '\u{030c}', 'ǔ'),
    ('v', '\u{0303}', 'ṽ'),
    ('w', '\u{0300}', 'ẁ'),
    ('w', '\u{0301}', 'ẃ'),
    ('w', '\u{0302}', 'ŵ'),
    ('w', '\u{0307}', 'ẇ'),
    ('w', '\u{0308}', 'ẅ'),
    ('x', '\u{0307}', 'ẋ'),
    ('x', '\u{0308}', 'ẍ'),
    ('y', '\u{0300}', 'ỳ'),
    ('y', '\u{0301}', 'ý'),
    ('y', '\u{0302}', 'ŷ'),
    ('y', '\u{0303}', 'ỹ'),
    ('y', '\u{0307}', 'ẏ'),
    ('y', '\u{0308}', 'ÿ'),
    ('z', '\u{0301}', 'ź'),
    ('z', '\u{0302}', 'ẑ'),
    ('z', '\u{0307}', 'ż'),
    ('z', '\u{030c}', 'ž'),
    ('A', '\u{0300}', 'À'),
    ('A', '\u{0301}', 'Á'),
    ('A', '\u{0302}', 'Â'),
    ('A', '\u{0303}', 'Ã'),
    ('A', '\u{0306}', 'Ă'),
    ('A', '\u{0307}', 'Ȧ'),
    ('A', '\u{0308}', 'Ä'),
    ('A', '\u{0328}', 'Ą'),
    ('A', '\u{030c}', 'Ǎ'),
    ('B', '\u{0307}', 'Ḃ'),
    ('C', '\u{0301}', 'Ć'),
    ('C', '\u{0302}', 'Ĉ'),
    ('C', '\u{0307}', 'Ċ'),
    ('C', '\u{0327}', 'Ç'),
    ('C', '\u{030c}', 'Č'),
    ('D', '\u{0307}', 'Ḋ'),
    ('D', '\u{0327}', 'Ḑ'),
    ('D', '\u{030c}', 'Ď'),
    ('E', '\u{0300}', 'È'),
    ('E', '\u{0301}', 'É'),
    ('E', '\u{0302}', 'Ê'),
    ('E', '\u{0303}', 'Ẽ'),
    ('E', '\u{0306}', 'Ĕ'),
    ('E', '\u{0307}', 'Ė'),
    ('E', '\u{0308}', 'Ë'),
    ('E', '\u{0327}', 'Ȩ'),
    ('E', '\u{0328}', 'Ę'),
    ('E', '\u{030c}', 'Ě'),
    ('F', '\u{0307}', 'Ḟ'),
    ('G', '\u{0301}', 'Ǵ'),
    ('G', '\u{0302}', 'Ĝ'),
    ('G', '\u{0306}', 'Ğ'),
    ('G', '\u{0307}', 'Ġ'),
    ('G', '\u{0327}', 'Ģ'),
    ('G', '\u{030c}', 'Ǧ'),
    ('H', '\u{0302}', 'Ĥ'),
    ('H', '\u{0307}', 'Ḣ'),
    ('H', '\u{0308}', 'Ḧ'),
    ('H', '\u{0327}', 'Ḩ'),
    ('H', '\u{030c}', 'Ȟ'),
    ('I', '\u{0300}', 'Ì'),
    ('I', '\u{0301}', 'Í'),
    ('I', '\u{0302}', 'Î'),
    ('I', '\u{0303}', 'Ĩ'),
    ('I', '\u{0306}', 'Ĭ'),
    ('I', '\u{0307}', 'İ'),
    ('I', '\u{0308}', 'Ï'),
    ('I', '\u{0328}', 'Į'),
    ('I', '\u{030c}', 'Ǐ'),
    ('J', '\u{0302}', 'Ĵ'),
    ('K', '\u{0301}', 'Ḱ'),
    ('K', '\u{0327}', 'Ķ'),
    ('K', '\u{030c}', 'Ǩ'),
    ('L', '\u{0301}', 'Ĺ'),
    ('L', '\u{0327}', 'Ļ'),
    ('L', '\u{030c}', 'Ľ'),
    ('M', '\u{0301}', 'Ḿ'),
    ('M', '\u{0307}', 'Ṁ'),
    ('N', '\u{0300}', 'Ǹ'),
    ('N', '\u{0301}', 'Ń'),
    ('N', '\u{0303}', 'Ñ'),
    ('N', '\u{0307}', 'Ṅ'),
    ('N', '\u{0327}', 'Ņ'),
    ('N', '\u{030c}', 'Ň'),
    ('O', '\u{0300}', 'Ò'),
    ('O', '\u{0301}', 'Ó'),
    ('O', '\u{0302}', 'Ô'),
    ('O', '\u{0303}', 'Õ'),
    ('O', '\u{0306}', 'Ŏ'),
    ('O', '\u{0307}', 'Ȯ'),
    ('O', '\u{0308}', 'Ö'),
    ('O', '\u{0328}', 'Ǫ'),
    ('O', '\u{030c}', 'Ǒ'),
    ('P', '\u{0301}', 'Ṕ'),
    ('P', '\u{0307}', 'Ṗ'),
    ('R', '\u{0301}', 'Ŕ'),
    ('R', '\u{0307}', 'Ṙ'),
    ('R', '\u{0327}', 'Ŗ'),
    ('R', '\u{030c}', 'Ř'),
    ('S', '\u{0301}', 'Ś'),
    ('S', '\u{0302}', 'Ŝ'),
    ('S', '\u{0307}', 'Ṡ'),
    ('S', '\u{0327}', 'Ş'),
    ('S', '\u{030c}', 'Š'),
    ('T', '\u{0307}', 'Ṫ'),
    ('T', '\u{0327}', 'Ţ'),
    ('T', '\u{030c}', 'Ť'),
    ('U', '\u{0300}', 'Ù'),
    ('U', '\u{0301}', 'Ú'),
    ('U', '\u{0302}', 'Û'),
    ('U', '\u{0303}', 'Ũ'),
    ('U', '\u{0306}', 'Ŭ'),
    ('U', '\u{0308}', 'Ü'),
    ('U', '\u{0328}', 'Ų'),
    ('U', '\u{030c}', 'Ǔ'),
    ('V', '\u{0303}', 'Ṽ'),
    ('W', '\u{0300}', 'Ẁ'),
    ('W', '\u{0301}', 'Ẃ'),
    ('W', '\u{0302}', 'Ŵ'),
    ('W', '\u{0307}', 'Ẇ'),
    ('W', '\u{0308}', 'Ẅ'),
    ('X', '\u{0307}', 'Ẋ'),
    ('X', '\u{0308}', 'Ẍ'),
    ('Y', '\u{0300}', 'Ỳ'),
    ('Y', '\u{0301}', 'Ý'),
    ('Y', '\u{0302}', 'Ŷ'),
    ('Y', '\u{0303}', 'Ỹ'),
    ('Y', '\u{0307}', 'Ẏ'),
    ('Y', '\u{0308}', 'Ÿ'),
    ('Z', '\u{0301}', 'Ź'),
    ('Z', '\u{0302}', 'Ẑ'),
    ('Z', '\u{0307}', 'Ż'),
    ('Z', '\u{030c}', 'Ž'),
    ('и', '\u{0300}', 'ѝ'),
    ('и', '\u{0306}', 'й'),
    ('и', '\u{0308}', 'ӥ'),
    ('И', '\u{0300}', 'Ѝ'),
    ('И', '\u{0306}', 'Й'),
    ('И', '\u{0308}', 'Ӥ'),
    ('е', '\u{0300}', 'ѐ'),
    ('е', '\u{0306}', 'ӗ'),
    ('е', '\u{0308}', 'ё'),
    ('Е', '\u{0300}', 'Ѐ'),
    ('Е', '\u{0306}', 'Ӗ'),
    ('Е', '\u{0308}', 'Ё'),
];

/// The text with each letter and following combining mark replaced by the composed letter.
pub(crate) fn compose_marks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let composed = chars.peek().and_then(|m| {
            COMPOSED
                .iter()
                .find(|(b, mark, _)| *b == c && mark == m)
                .map(|(_, _, done)| *done)
        });
        if let Some(done) = composed {
            chars.next();
            out.push(done);
        } else {
            out.push(c);
        }
    }
    out
}

/// The word without letter case, accents and typographic apostrophes.
pub(crate) fn fold(word: &str) -> String {
    word.chars()
        .flat_map(char::to_lowercase)
        // A separate combining mark reads like the composed letter (canonical equivalence).
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ą' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' | 'ę' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ı' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' | 'ć' | 'č' => 'c',
            'ś' | 'ş' => 's',
            'ğ' => 'g',
            'ł' => 'l',
            'й' => 'и',
            'ё' => 'е',
            'ż' | 'ź' | 'ž' => 'z',
            'ń' | 'ñ' => 'n',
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
                    "$c" => {
                        // A clock reading such as `17:06`.
                        let clock = token.contains(':')
                            && token.bytes().next().is_some_and(|b| b.is_ascii_digit());
                        if !clock {
                            ok = false;
                            break;
                        }
                        captured[0] = token;
                    }
                    _ => {
                        if fold(part) != fold(token) {
                            ok = false;
                            break;
                        }
                    }
                }
            }
            if ok {
                for word in to.split(' ').filter(|w| !w.is_empty()) {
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
/// language. English, Danish, Norwegian, Polish, Portuguese, Romanian, Russian, Spanish,
/// Swedish and Turkish have ordinal text in this version; another language keeps the English
/// text.
///
/// # Errors
/// [`crate::Error::SetInvalidArguments`] for a day outside 1 to 31.
///
/// # References
///
/// - Method: `docs/methods/language.md#day_ordinal` (definition).
/// - Sources: none needed; see the method section.
pub fn day_ordinal(language: &str, day: i64) -> crate::Result<String> {
    if !(1..=31).contains(&day) {
        return Err(crate::Error::SetInvalidArguments);
    }
    Ok(WordTable::selected(language).ordinal(day))
}

/// The ordinal text of a number that can be a fraction or outside the days of a month, in the
/// selected language. A fraction is cut to its whole part (`1.5` gives `1st`). A number from 32
/// up has no ordinal text: the result is `Ok(None)`.
///
/// # Errors
/// [`crate::Error::SetInvalidArguments`] for a number below 1, and for a number that is not
/// finite.
///
/// # References
///
/// - Method: `docs/methods/language.md#day_ordinal_of` (definition).
/// - Sources: none needed; see the method section.
pub fn day_ordinal_of(language: &str, value: f64) -> crate::Result<Option<String>> {
    if !value.is_finite() || value < 1.0 {
        return Err(crate::Error::SetInvalidArguments);
    }
    if value >= 32.0 {
        return Ok(None);
    }
    day_ordinal(language, value.trunc() as i64).map(Some)
}

/// The English day number with its suffix.
///
/// # References
///
/// - Method: `docs/methods/language.md#english_ordinal` (definition).
/// - Sources: none needed; see the method section.
pub fn english_ordinal(day: i64) -> String {
    let suffix = match (day % 100, day % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{day}{suffix}")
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
    fn numbers_that_are_not_days_have_no_ordinal_or_an_error() {
        assert_eq!(day_ordinal_of("English", 32.0), Ok(None));
        assert_eq!(day_ordinal_of("English", 1e300), Ok(None));
        assert_eq!(day_ordinal_of("English", 1.5), Ok(Some("1st".to_string())));
        assert!(day_ordinal_of("English", 0.0).is_err());
        assert!(day_ordinal_of("English", -1.0).is_err());
        assert!(day_ordinal_of("English", f64::NAN).is_err());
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
