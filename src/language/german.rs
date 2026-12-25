//! The German word table. Months and weekdays: Unicode CLDR 49.1.0, `de/ca-gregorian.json`
//! (formatting names, wide and abbreviated). The form `Jän` for `%b` of January, `FM` and `EM`,
//! the letters of `%v`, `Maerz`, `Mittag` and the phrase words come from the scenarios
//! (`spec/features/languages/phrases.feature`) and from `de/dateFields.json`.

use super::{Extra, Names, OrdinalStyle, WordTable};

const PHRASES: &[(&str, &str)] = &[
    ("übermorgen", "overmorrow"),
    ("uebermorgen", "overmorrow"),
    ("letzten", "last"),
    ("letzte", "last"),
    ("nächsten", "next"),
    ("naechsten", "next"),
    ("zweite", "second"),
    ("dritte", "third"),
    ("im", "of"),
    ("tagen", "days"),
    ("tage", "days"),
    ("tag", "day"),
    ("stunden", "hours"),
    ("stunde", "hour"),
    ("wochen", "weeks"),
    ("woche", "week"),
    ("monaten", "months"),
    ("monate", "months"),
    ("monat", "month"),
    ("jahren", "years"),
    ("jahre", "years"),
    ("jahr", "year"),
    ("minuten", "minutes"),
    ("minute", "minute"),
    ("sekunden", "seconds"),
    ("sekunde", "second"),
    ("jeden", "every"),
    ("um", "at"),
    ("mitternacht", "midnight"),
    ("mittag", "noon"),
    ("nachm.", "pm"),
    ("nachm", "pm"),
    ("ein", "1"),
    ("zwei", "2"),
    ("drei", "3"),
    ("vier", "4"),
    ("fünf", "5"),
    ("sechs", "6"),
    ("sieben", "7"),
    ("acht", "8"),
    ("neun", "9"),
    ("zehn", "10"),
    ("zwanzig", "20"),
    ("dreißig", "30"),
    ("vierzig", "40"),
    ("fünfzig", "50"),
];

/// The German table.
pub(super) fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("Januar", &["Jän", "Jan"]),
            n("Februar", &["Feb"]),
            n("März", &["Mär", "März", "Maerz"]),
            n("April", &["Apr"]),
            n("Mai", &["Mai"]),
            n("Juni", &["Juni", "Jun"]),
            n("Juli", &["Juli", "Jul"]),
            n("August", &["Aug"]),
            n("September", &["Sep", "Sept"]),
            n("Oktober", &["Okt"]),
            n("November", &["Nov"]),
            n("Dezember", &["Dez"]),
        ],
        weekdays: [
            n("Montag", &["Mo"]),
            n("Dienstag", &["Di"]),
            n("Mittwoch", &["Mi"]),
            n("Donnerstag", &["Do"]),
            n("Freitag", &["Fr"]),
            n("Samstag", &["Sa"]),
            n("Sonntag", &["So"]),
        ],
        extra: Extra {
            yesterday: "gestern",
            today: "heute",
            tomorrow: "morgen",
            noon: "mittag",
            am: "FM",
            pm: "EM",
            weekday_letters: ["M", "Di", "Mi", "Do", "Fr", "Sa", "So"],
            ordinal: OrdinalStyle::Period,
            ordinal_dot: true,
            phrases: PHRASES,
            ago_before: "vor",
            ..Extra::default()
        },
    }
}
