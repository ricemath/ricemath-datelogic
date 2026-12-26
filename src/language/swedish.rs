//! The word table of Swedish. Names: Unicode CLDR 49.1.0, `sv/ca-gregorian.json` (formatting
//! names, wide, abbreviated and short). Capital letters, the three-letter forms, the day
//! phrases, `kl` and the half-day texts `FM` and `EM` come from the scenarios.

use super::{Extra, OrdinalStyle, Spec, WordTable};

/// Swedish words and phrases with their English meaning (scenarios, `phrases.feature`).
const LEXICON: &[(&str, &str)] = &[
    ("igår", "yesterday"),
    ("imorgon", "tomorrow"),
    ("i morgon", "tomorrow"),
    ("i går", "yesterday"),
    ("i dag", "today"),
    ("i gar", "yesterday"),
    ("i övermorgon", "overmorrow"),
    ("övermorgon", "overmorrow"),
    ("i förrgår", "ereyesterday"),
    ("förrgår", "ereyesterday"),
    ("nu", "now"),
    ("kl.", "at"),
    ("den", ""),
    ("och", ""),
    ("för", ""),
    ("på morgonen", "am"),
    ("på eftermiddagen", "pm"),
    ("arbetsdag", "business day"),
    ("arbetsdagar", "business days"),
    ("första", "first"),
    ("tredje", "third"),
    ("sista", "last"),
    ("i", "of"),
    ("idag", "today"),
    ("förra", "last"),
    ("senaste", "last"),
    ("nästa", "next"),
    ("andra", "second"),
    ("om", "in|of"),
    ("sedan", "ago"),
    ("dag", "day"),
    ("dagar", "days"),
    ("vecka", "week"),
    ("veckor", "weeks"),
    ("månad", "month"),
    ("månader", "months"),
    ("år", "year"),
    ("timme", "hour"),
    ("timmar", "hours"),
    ("minut", "minute"),
    ("minuter", "minutes"),
    ("sekund", "second"),
    ("sekunder", "seconds"),
    ("varje", "every"),
    ("tre", "three"),
    ("fyra", "four"),
    ("fem", "five"),
    ("sex", "six"),
    ("kl", "at"),
    ("klockan", "at"),
    ("midnatt", "midnight"),
    ("mitt på dagen", "noon"),
    ("em", "pm"),
    ("fm", "am"),
];

/// The Swedish table.
pub(super) fn table() -> Option<WordTable> {
    Spec {
        months: [
            "januari",
            "februari",
            "mars",
            "april",
            "maj",
            "juni",
            "juli",
            "augusti",
            "september",
            "oktober",
            "november",
            "december",
        ],
        month_abbreviations: [
            "jan", "feb", "mars", "apr", "maj", "juni", "juli", "aug", "sep", "okt", "nov", "dec",
        ],
        days: [
            "måndag", "tisdag", "onsdag", "torsdag", "fredag", "lördag", "söndag",
        ],
        day_abbreviations: ["mån", "tis", "ons", "tors", "fre", "lör", "sön"],
        day_short: ["må", "ti", "on", "to", "fr", "lö", "sö"],
        capital: true,
        extra: Extra {
            clock_prefix: "kl",
            lexicon: LEXICON,
            ordinal: OrdinalStyle::SwedishColon,
            am: "FM",
            pm: "EM",
            prefix_letters: true,
            words: &[
                ("varje", "every"),
                ("dag", "day"),
                ("dagen", "day"),
                ("dagar", "days"),
                ("sista", "last"),
                ("i", "of"),
                ("månad", "month"),
            ],
            ..Extra::default()
        },
    }
    .into_table()
}
