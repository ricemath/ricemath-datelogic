//! Polish words. Months and weekdays: Unicode CLDR 49.1.0, `data/cldr-49.1.0/pl/ca-gregorian.json`
//! (formatting names, wide, and abbreviated without the final period). Day words and the
//! ordinal form (`1.`) come from the scenarios.

use super::{Extra, Names, OrdinalStyle, WordTable};

/// The Polish word table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("stycznia", &["sty"]),
            n("luty", &["lut", "lutego"]),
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
            n("poniedziałek", &["po", "pon"]),
            n("wtorek", &["wt", "wto"]),
            n("środa", &["śr", "śro"]),
            n("czwartek", &["cz", "czw"]),
            n("piątek", &["pt", "pią"]),
            n("sobota", &["so", "sob"]),
            n("niedziela", &["ni", "nie", "niedz"]),
        ],
        extra: Extra {
            yesterday: "wczoraj",
            today: "dzisaj",
            tomorrow: "jutro",
            noon: "południe",
            weekday_letters: ["p", "w", "ś.", "c", "p", "s", "n"],
            months_alone: [
                "styczeń",
                "luty",
                "marzec",
                "kwiecień",
                "maj",
                "czerwiec",
                "lipiec",
                "sierpień",
                "wrzesień",
                "październik",
                "listopad",
                "grudzień",
            ],
            ordinal: OrdinalStyle::Period,
            ..Extra::default()
        },
    }
}

/// The day number with a final period.
pub fn ordinal(day: i64) -> String {
    format!("{day}.")
}
