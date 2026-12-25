//! Catalan words. Source: Unicode CLDR 49.1.0, `data/cldr-49.1.0/ca/ca-gregorian.json` (month
//! and weekday names, abbreviated forms). The capital letters, the three-letter short forms used
//! for output, the ordinal endings, the letters of the weekdays and the phrase words come from
//! the scenarios `spec/features/languages/phrases.feature` and
//! `spec/features/rendering/language-rendering.feature`.

use super::{Extra, Names, OrdinalStyle, WordTable};

/// The Catalan table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("Gener", &["Gen", "gen."]),
            n("Febrer", &["Feb", "febr."]),
            n("Març", &["Mar"]),
            n("Abril", &["Abr"]),
            n("Maig", &["Mai"]),
            n("Juny", &["Jun"]),
            n("Juliol", &["Jul"]),
            n("Agost", &["Ago", "ag."]),
            n("Setembre", &["Set"]),
            n("Octubre", &["Oct"]),
            n("Novembre", &["Nov"]),
            n("Desembre", &["Des"]),
        ],
        weekdays: [
            n("Dilluns", &["Dll", "dl."]),
            n("Dimarts", &["Dmt", "dt."]),
            n("Dimecres", &["Dmc", "dc."]),
            n("Dijous", &["Dij", "dj."]),
            n("Divendres", &["Div", "dv."]),
            n("Dissabte", &["Dis", "ds."]),
            n("Diumenge", &["Diu", "dg."]),
        ],
        extra: Extra {
            yesterday: "ahir",
            today: "avui",
            tomorrow: "demà",
            ordinal: OrdinalStyle::Catalan,
            letters: ["Dl", "Dm", "Dc", "Dj", "Dv", "Ds", "Du"],
            phrases: PHRASES,
            rewrite: true,
            orders: ORDERS,
            ..Extra::default()
        },
    }
}

const PHRASES: &[(&str, &str)] = &[
    ("dema passat", "overmorrow"),
    ("abans d'ahir", "ereyesterday"),
    ("ahir", "yesterday"),
    ("dema", "tomorrow"),
    ("avui", "today"),
    ("a les", "at"),
    ("de la tarda", "pm"),
    ("de la nit", "pm"),
    ("del mati", "am"),
    ("migdia", "noon"),
    ("mitjanit", "midnight"),
    ("fa", "ago"),
    ("passat", "last"),
    ("proper", "next"),
    ("darrer", "last"),
    ("darrera", "last"),
    ("1r", "first"),
    ("2n", "second"),
    ("3r", "third"),
    ("4t", "fourth"),
    ("de", "of"),
    ("cada", "every"),
    ("dies", "days"),
    ("dia", "day"),
    ("setmanes", "weeks"),
    ("setmana", "week"),
    ("mesos", "months"),
    ("mes", "month"),
    ("hores", "hours"),
    ("hora", "hour"),
    ("minuts", "minutes"),
    ("minut", "minute"),
    ("segons", "seconds"),
    ("segon", "second"),
    ("quatre", "four"),
    ("trenta", "thirty"),
];

const ORDERS: &[(&str, &str)] = &[
    ("ago $1 $2", "$1 $2 ago"),
    ("$1 last", "last $1"),
    ("$1 next", "next $1"),
];
