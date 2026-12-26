//! The word table of Norwegian (Bokmål). Names: Unicode CLDR 49.1.0, `no/ca-gregorian.json`
//! (formatting names, wide, abbreviated and short). Lowercase names, the three-letter forms,
//! the day phrases and the half-day texts `FM` and `EM` come from the scenarios.

use super::{Extra, OrdinalStyle, Spec, WordTable};

/// Norwegian words and phrases with their English meaning (scenarios, `phrases.feature`).
/// The words `på` and `om` before a month are not listed: the scenarios reject `på`.
const LEXICON: &[(&str, &str)] = &[
    ("i går", "yesterday"),
    ("i morgen", "tomorrow"),
    ("i dag", "today"),
    ("siste", "last"),
    ("neste", "next"),
    ("andre", "second"),
    ("om", "in|of"),
    ("siden", "ago"),
    ("dag", "day"),
    ("dager", "days"),
    ("uke", "week"),
    ("uker", "weeks"),
    ("måned", "month"),
    ("måneder", "months"),
    ("år", "year"),
    ("time", "hour"),
    ("timer", "hours"),
    ("minutt", "minute"),
    ("minutter", "minutes"),
    ("sekund", "second"),
    ("sekunder", "seconds"),
    ("hver", "every"),
    ("tre", "three"),
    ("fire", "four"),
    ("fem", "five"),
    ("seks", "six"),
    ("kl", "at"),
    ("klokken", "at"),
    ("midnatt", "midnight"),
    ("midt på dagen", "noon"),
    ("em", "pm"),
    ("fm", "am"),
    ("idag", "today"),
    ("imorgen", "tomorrow"),
    ("igår", "yesterday"),
    ("nå", "now"),
    ("overmorgen", "overmorrow"),
    ("i overmorgen", "overmorrow"),
    ("forgårs", "ereyesterday"),
    ("i forgårs", "ereyesterday"),
    ("for", ""),
    ("og", "and"),
    ("den", ""),
    ("første", "first"),
    ("tredje", "3rd"),
    ("i", "of"),
    ("kl.", "at"),
    ("forrige", "last"),
    ("sist", "last"),
    ("om morgenen", "am"),
    ("om ettermiddagen", "pm"),
    ("arbeidsdag", "business day"),
    ("arbeidsdager", "business days"),
];

/// The Norwegian table.
pub(super) fn table() -> Option<WordTable> {
    Spec {
        months: [
            "januar",
            "februar",
            "mars",
            "april",
            "mai",
            "juni",
            "juli",
            "august",
            "september",
            "oktober",
            "november",
            "desember",
        ],
        month_abbreviations: [
            "jan", "feb", "mars", "apr", "mai", "juni", "juli", "aug", "sep", "okt", "nov", "des",
        ],
        days: [
            "mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag", "søndag",
        ],
        day_abbreviations: ["man", "tir", "ons", "tor", "fre", "lør", "søn"],
        day_short: ["ma", "ti", "on", "to", "fr", "lø", "sø"],
        capital: false,
        extra: Extra {
            ordinal_dot: true,
            lexicon: LEXICON,
            ordinal: OrdinalStyle::NorwegianWords,
            am: "FM",
            pm: "EM",
            prefix_letters: true,
            decimal_clock: true,
            ..Extra::default()
        },
    }
    .into_table()
}
