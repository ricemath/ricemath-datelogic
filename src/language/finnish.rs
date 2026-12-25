//! The Finnish word table. Months and weekdays: Unicode CLDR 49.1.0, `fi/ca-gregorian.json`
//! (abbreviated names, and the wide names without their case ending). The case forms
//! (`helmikuuta`, `syyskuun`, `maanantaina`), `yesterdayeilen`, and the phrase words come from
//! the scenarios (`spec/features/languages/phrases.feature`) and from `fi/dateFields.json`.

use super::{Extra, Names, OrdinalStyle, WordTable};

const PHRASES: &[(&str, &str)] = &[
    ("ylihuomenna", "day after tomorrow"),
    ("toissapäivänä", "day before yesterday"),
    ("viime", "last"),
    ("ensi", "next"),
    ("viimeinen", "last"),
    ("sitten", "ago"),
    ("myöhemmin", "from now"),
    ("päivää", "days"),
    ("päivä", "day"),
    ("tuntia", "hours"),
    ("tunti", "hour"),
    ("viikkoa", "weeks"),
    ("viikko", "week"),
    ("kuukautta", "months"),
    ("kuukausi", "month"),
    ("vuotta", "years"),
    ("vuosi", "year"),
    ("minuuttia", "minutes"),
    ("minuutti", "minute"),
    ("sekuntia", "seconds"),
    ("sekunti", "second"),
    ("joka", "every"),
    ("kello", "at"),
    ("keskiyö", "midnight"),
    ("keskipäivä", "noon"),
    ("illalla", "pm"),
    ("yksi", "1"),
    ("kaksi", "2"),
    ("kolme", "3"),
    ("neljä", "4"),
    ("viisi", "5"),
    ("kuusi", "6"),
    ("seitsemän", "7"),
    ("kahdeksan", "8"),
    ("yhdeksän", "9"),
    ("kymmenen", "10"),
];

/// The Finnish table.
pub(super) fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("tammikuu", &["tammi", "tammikuuta", "tammikuun"]),
            n("helmikuu", &["helmi", "helmikuuta", "helmikuun"]),
            n("maaliskuu", &["maalis", "maaliskuuta", "maaliskuun"]),
            n("huhtikuu", &["huhti", "huhtikuuta", "huhtikuun"]),
            n("toukokuu", &["touko", "toukokuuta", "toukokuun"]),
            n("kesäkuu", &["kesä", "kesäkuuta", "kesäkuun"]),
            n("heinäkuu", &["heinä", "heinäkuuta", "heinäkuun"]),
            n("elokuu", &["elo", "elokuuta", "elokuun"]),
            n("syyskuu", &["syys", "syyskuuta", "syyskuun"]),
            n("lokakuu", &["loka", "lokakuuta", "lokakuun"]),
            n("marraskuu", &["marras", "marraskuuta", "marraskuun"]),
            n("joulukuu", &["joulu", "joulukuuta", "joulukuun"]),
        ],
        weekdays: [
            n("maanantai", &["ma", "maanantaina"]),
            n("tiistai", &["ti", "tiistaina"]),
            n("keskiviikko", &["ke", "keskiviikkona"]),
            n("torstai", &["to", "torstaina"]),
            n("perjantai", &["pe", "perjantaina"]),
            n("lauantai", &["la", "lauantaina"]),
            n("sunnuntai", &["su", "sunnuntaina"]),
        ],
        extra: Extra {
            yesterday: "yesterdayeilen",
            today: "tänään",
            tomorrow: "huomenna",
            am: "AM",
            pm: "PM",
            letters: ["ma", "ti", "ke", "to", "pe", "la", "su"],
            ordinal: OrdinalStyle::Period,
            phrases: PHRASES,
            ..Extra::default()
        },
    }
}
