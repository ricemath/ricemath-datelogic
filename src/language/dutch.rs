//! The Dutch word table. Months and weekdays: Unicode CLDR 49.1.0, `nl/ca-gregorian.json`
//! (formatting names, wide and abbreviated). The short forms `zon` and `oct`, the lower case
//! `am` and `pm`, the letters of `%v`, and the phrase words come from the scenarios
//! (`spec/features/languages/phrases.feature`) and from `nl/dateFields.json`.

use super::{Extra, Names, OrdinalStyle, WordTable};

const PHRASES: &[(&str, &str)] = &[
    ("overmorgen", "day after tomorrow"),
    ("eergisteren", "day before yesterday"),
    ("vorige", "last"),
    ("volgende", "next"),
    ("laatste", "last"),
    ("tweede", "second"),
    ("derde", "third"),
    ("van", "of"),
    ("over", "in"),
    ("geleden", "ago"),
    ("dagen", "days"),
    ("dag", "day"),
    ("uren", "hours"),
    ("uur", "hours"),
    ("weken", "weeks"),
    ("week", "week"),
    ("maanden", "months"),
    ("maand", "month"),
    ("jaren", "years"),
    ("jaar", "year"),
    ("minuten", "minutes"),
    ("minuut", "minute"),
    ("seconden", "seconds"),
    ("seconde", "second"),
    ("elke", "every"),
    ("om", "at"),
    ("middernacht", "midnight"),
    ("noen", "noon"),
    ("een", "1"),
    ("twee", "2"),
    ("drie", "3"),
    ("vier", "4"),
    ("vijf", "5"),
    ("zes", "6"),
    ("zeven", "7"),
    ("acht", "8"),
    ("negen", "9"),
    ("tien", "10"),
    ("twintig", "20"),
    ("dertig", "30"),
    ("veertig", "40"),
    ("vijftig", "50"),
];

/// The Dutch table.
pub(super) fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("januari", &["jan"]),
            n("februari", &["feb"]),
            n("maart", &["mrt", "maa"]),
            n("april", &["apr"]),
            n("mei", &["mei"]),
            n("juni", &["jun"]),
            n("juli", &["jul"]),
            n("augustus", &["aug"]),
            n("september", &["sep", "sept"]),
            n("oktober", &["oct", "okt"]),
            n("november", &["nov"]),
            n("december", &["dec"]),
        ],
        weekdays: [
            n("maandag", &["ma"]),
            n("dinsdag", &["di"]),
            n("woensdag", &["wo"]),
            n("donderdag", &["do"]),
            n("vrijdag", &["vr"]),
            n("zaterdag", &["za"]),
            n("zondag", &["zon", "zo"]),
        ],
        extra: Extra {
            yesterday: "gisteren",
            today: "vandaag",
            tomorrow: "morgen",
            hour_mark: "u",
            am: "am",
            pm: "pm",
            letters: ["M", "D", "W", "D", "V", "Z", "Zo"],
            ordinal: OrdinalStyle::Dutch,
            phrases: PHRASES,
            ago_before: "",
            ..Extra::default()
        },
    }
}
