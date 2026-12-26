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
            n("Febrer", &["Feb", "febr.", "febr"]),
            n("Març", &["Mar"]),
            n("Abril", &["Abr"]),
            n("Maig", &["Mai"]),
            n("Juny", &["Jun"]),
            n("Juliol", &["Jul"]),
            n("Agost", &["Ago", "ag.", "ag"]),
            n("Setembre", &["Set"]),
            n("Octubre", &["Oct"]),
            n("Novembre", &["Nov"]),
            n("Desembre", &["Des"]),
        ],
        weekdays: [
            n("Dilluns", &["Dll", "dl.", "dl"]),
            n("Dimarts", &["Dmt", "dt.", "dt"]),
            n("Dimecres", &["Dmc", "dc.", "dc"]),
            n("Dijous", &["Dij", "dj.", "dj"]),
            n("Divendres", &["Div", "dv.", "dv"]),
            n("Dissabte", &["Dis", "ds.", "ds"]),
            n("Diumenge", &["Diu", "dg.", "dg"]),
        ],
        extra: Extra {
            yesterday: "ahir",
            today: "avui",
            tomorrow: "demà",
            hour_mark: "h",
            alone: &[("ara", "now")],
            ordinal_marks: &["r", "n", "t", "è", "a", "º"],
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
    ("abans d' ahir", "ereyesterday"),
    ("abans-d'ahir", "ereyesterday"),
    ("d' aquí a", "in"),
    ("al migdia", "noon"),
    ("a mitjanit", "midnight"),
    ("primer", "first"),
    ("últim", "last"),
    ("vinent", "next"),
    ("tres", "3"),
    ("any", "year"),
    ("anys", "years"),
    ("i", ""),
    ("el", ""),
    ("la", ""),
    ("l'", ""),
    ("d'", "of"),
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
    ("cada tercer dia", "every 3 days"),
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
