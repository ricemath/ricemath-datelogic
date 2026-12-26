//! The word table of Danish. Names: Unicode CLDR 49.1.0, `da/ca-gregorian.json` (formatting
//! names, wide and abbreviated). Capital letters, the three-letter forms, the day phrases and
//! the half-day texts `FM` and `EM` come from the scenarios.

use super::{Extra, OrdinalStyle, Spec, WordTable};

/// Danish words and phrases with their English meaning (scenarios, `phrases.feature`).
const LEXICON: &[(&str, &str)] = &[
    ("igår", "yesterday"),
    ("imorgen", "tomorrow"),
    ("idag", "today"),
    ("sidste", "last"),
    ("forrige", "last"),
    ("næste", "next"),
    ("anden", "second"),
    ("om", "in|of"),
    ("siden", "ago"),
    ("dag", "day"),
    ("dage", "days"),
    ("uge", "week"),
    ("uger", "weeks"),
    ("måned", "month"),
    ("måneder", "months"),
    ("år", "year"),
    ("time", "hour"),
    ("timer", "hours"),
    ("minut", "minute"),
    ("minutter", "minutes"),
    ("sekund", "second"),
    ("sekunder", "seconds"),
    ("hver", "every"),
    ("tre", "three"),
    ("fire", "four"),
    ("fem", "five"),
    ("seks", "six"),
    ("tredive", "thirty"),
    ("kl", "at"),
    ("klokken", "at"),
    ("midnat", "midnight"),
    ("midt på dagen", "noon"),
    ("e.m.", "pm"),
    ("f.m.", "am"),
    ("em", "pm"),
    ("fm", "am"),
    ("i dag", "today"),
    ("i morgen", "tomorrow"),
    ("i går", "yesterday"),
    ("nu", "now"),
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
    ("om morgenen", "am"),
    ("om eftermiddagen", "pm"),
    ("arbejdsdag", "business day"),
    ("arbejdsdage", "business days"),
];

/// The Danish table.
pub(super) fn table() -> Option<WordTable> {
    Spec {
        months: [
            "januar",
            "februar",
            "marts",
            "april",
            "maj",
            "juni",
            "juli",
            "august",
            "september",
            "oktober",
            "november",
            "december",
        ],
        month_abbreviations: [
            "jan", "feb", "mar", "apr", "maj", "jun", "jul", "aug", "sep", "okt", "nov", "dec",
        ],
        days: [
            "mandag", "tirsdag", "onsdag", "torsdag", "fredag", "lørdag", "søndag",
        ],
        day_abbreviations: ["man", "tirs", "ons", "tors", "fre", "lør", "søn"],
        day_short: ["ma", "ti", "on", "to", "fr", "lø", "sø"],
        capital: true,
        extra: Extra {
            ordinal_dot: true,
            lexicon: LEXICON,
            ordinal: OrdinalStyle::Dot,
            am: "FM",
            pm: "EM",
            prefix_letters: true,
            ..Extra::default()
        },
    }
    .into_table()
}
