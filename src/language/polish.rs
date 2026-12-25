//! Polish words. Months and weekdays: Unicode CLDR 49.1.0, `data/cldr-49.1.0/pl/ca-gregorian.json`
//! (formatting names, wide, and abbreviated without the final period). Day words and the
//! ordinal form (`1.`) come from the scenarios.

use super::{Extra, Names, WordTable};

/// The Polish word table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("stycznia", &["sty"]),
            n("lutego", &["lut"]),
            n("marca", &["mar"]),
            n("kwietnia", &["kwi"]),
            n("maja", &["maj"]),
            n("czerwca", &["cze"]),
            n("lipca", &["lip"]),
            n("sierpnia", &["sie"]),
            n("września", &["wrz"]),
            n("października", &["paź"]),
            n("listopada", &["lis"]),
            n("grudnia", &["gru"]),
        ],
        weekdays: [
            n("poniedziałek", &["pon", "po"]),
            n("wtorek", &["wto", "wt"]),
            n("środa", &["śro", "śr"]),
            n("czwartek", &["czw", "cz"]),
            n("piątek", &["pią", "pt"]),
            n("sobota", &["sob", "so"]),
            n("niedziela", &["nie", "niedz", "ni"]),
        ],
        extra: Extra {
            yesterday: "wczoraj",
            today: "dzisaj",
            tomorrow: "jutro",
            noon: "południe",
            ..Extra::default()
        },
    }
}

/// The day number with a final period.
pub fn ordinal(day: i64) -> String {
    format!("{day}.")
}
