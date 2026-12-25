//! Italian words. Source: Unicode CLDR 49.1.0, `data/cldr-49.1.0/it/ca-gregorian.json` (month and
//! weekday names, abbreviated forms). The capital letters, the output forms, the ordinal ending,
//! the weekday letters and the phrase words come from the scenarios
//! `spec/features/languages/phrases.feature` and `spec/features/rendering/language-rendering.feature`.

use super::{Extra, Names, OrdinalStyle, WordTable};

/// The Italian table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("Gennaio", &["Gen"]),
            n("Febbraio", &["Feb"]),
            n("Marzo", &["Mar"]),
            n("Aprile", &["Apr"]),
            n("Maggio", &["Mag"]),
            n("Giugno", &["Giu"]),
            n("Luglio", &["Lug"]),
            n("Agosto", &["Ago"]),
            n("Settembre", &["Set"]),
            n("Ottobre", &["Ott"]),
            n("Novembre", &["Nov"]),
            n("Dicembre", &["Dic"]),
        ],
        weekdays: [
            n("Lunedì", &["Lun"]),
            n("Martedì", &["Mar"]),
            n("Mercoledì", &["Mer"]),
            n("Giovedì", &["Gio"]),
            n("Venerdì", &["Ven"]),
            n("Sabato", &["Sab"]),
            n("Domenica", &["Dom"]),
        ],
        extra: Extra {
            yesterday: "ieri",
            today: "oggi",
            tomorrow: "domani",
            ordinal: OrdinalStyle::Italian,
            letters: ["L", "Ma", "Me", "G", "V", "S", "D"],
            phrases: PHRASES,
            rewrite: true,
            orders: ORDERS,
            ..Extra::default()
        },
    }
}

const PHRASES: &[(&str, &str)] = &[
    ("dopodomani", "overmorrow"),
    ("l'altroieri", "ereyesterday"),
    ("ieri", "yesterday"),
    ("domani", "tomorrow"),
    ("oggi", "today"),
    ("alle", "at"),
    ("mezzanotte", "midnight"),
    ("mezzogiorno", "noon"),
    ("scorso", "last"),
    ("prossimo", "next"),
    ("ultima", "last"),
    ("ultimo", "last"),
    ("primo", "first"),
    ("secondo", "second"),
    ("terzo", "third"),
    ("quarto", "fourth"),
    ("di", "of"),
    ("fra", "in"),
    ("fa", "ago"),
    ("dopo", "from now"),
    ("ogni", "every"),
    ("giorni", "days"),
    ("giorno", "day"),
    ("settimane", "weeks"),
    ("settimana", "week"),
    ("mesi", "months"),
    ("mese", "month"),
    ("anni", "years"),
    ("anno", "year"),
    ("ore", "hours"),
    ("ora", "hour"),
    ("minuti", "minutes"),
    ("minuto", "minute"),
    ("secondi", "seconds"),
    ("quattro", "four"),
];

const ORDERS: &[(&str, &str)] = &[];
