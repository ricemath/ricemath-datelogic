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
            "polish" => return Some(polish::table()),
            "russian" => return Some(russian::table()),
            "turkish" => return Some(turkish::table()),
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
                    ("september", "sep"),
                    ("oktober", "okt"),
                    ("november", "nov"),
                    ("december", "dec"),
                ],
                &[
                    ("maandag", "ma"),
                    ("dinsdag", "di"),
                    ("woensdag", "wo"),
                    ("donderdag", "do"),
                    ("vrijdag", "vr"),
                    ("zaterdag", "za"),
                    ("zondag", "zo"),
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

    /// A day number (1 to 53) written as this language writes it; a number that the style
    /// cannot write gets the plain digits.
    pub fn ordinal(&self, n: i64) -> String {
        match self.extra.ordinal {
            OrdinalStyle::English => english_ordinal(n),
            OrdinalStyle::Period => polish::ordinal(n),
            OrdinalStyle::Plain => russian::ordinal(n),
            OrdinalStyle::TurkishWords => turkish::ordinal(n).unwrap_or_else(|| n.to_string()),
        }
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
/// language. English has suffixes, Polish a final period, Russian the plain number and Turkish number words; a language that is not available
/// keeps the English text.
///
/// # Errors
/// [`crate::Error::SetInvalidArguments`] for a day outside 1 to 31.
pub fn day_ordinal(language: &str, day: i64) -> crate::Result<String> {
    if !(1..=31).contains(&day) {
        return Err(crate::Error::SetInvalidArguments);
    }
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
        assert_eq!(WordTable::selected("Turkish").weekday_of("çarşamba"), Some(3));
    }
}
