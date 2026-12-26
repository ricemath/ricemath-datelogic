//! Romanian words.
//!
//! Sources: Unicode CLDR 49.1.0 `data/cldr-49.1.0/ro/ca-gregorian.json` (month and weekday
//! names, formatting, wide and abbreviated) and `dateFields.json` (relative days). The short
//! month `mart`, the letter forms of the weekdays, the ordinal form `a 5-a`, the phrase words
//! (`fiecare`, `în urmă`, `ultima`, number words), the spelling with `î` and the accent-free
//! forms come from the scenarios.

use super::vocab::Vocab;
use super::{Extra, Names, OrdinalStyle, WordTable};

static VOCAB: Vocab = Vocab {
    words: &[
        ("ieri", "yesterday"),
        ("azi", "today"),
        ("astăzi", "today"),
        ("mîine", "tomorrow"),
        ("mâine", "tomorrow"),
        ("miine", "tomorrow"),
        ("poimîine", "overmorrow"),
        ("poimâine", "overmorrow"),
        ("poimiine", "overmorrow"),
        ("alaltăieri", "ereyesterday"),
        ("alaltaieri", "ereyesterday"),
        ("ultima", "last"),
        ("prima", "first"),
        ("următoarea", "next"),
        ("urmatoarea", "next"),
        ("astazi", "today"),
        ("maine", "tomorrow"),
        ("acum", "now"),
        ("peste", "in"),
        ("și", "and"),
        ("si", "and"),
        ("ora", "hour-mark"),
        ("anul", "year"),
        ("lunea", "monday"),
        ("dimineața", "am"),
        ("dimineata", "am"),
        ("după-amiaza", "pm"),
        ("dupa-amiaza", "pm"),
        ("în", "in"),
        ("la", "at"),
        ("amiază", "noon"),
        ("amiaza", "noon"),
        ("din", "of"),
        ("fiecare", "every"),
        ("zi", "day"),
        ("zile", "days"),
        ("săptămînă", "week"),
        ("săptămână", "week"),
        ("săptămîni", "weeks"),
        ("săptămâni", "weeks"),
        ("lună", "month"),
        ("luna", "month"),
        ("an", "year"),
        ("ani", "years"),
        ("oră", "hour"),
        ("ore", "hours"),
        ("minut", "minute"),
        ("minute", "minutes"),
        ("secundă", "second"),
        ("secunde", "seconds"),
        ("unu", "one"),
        ("un", "one"),
        ("săptămâna", "week"),
        ("saptamana", "week"),
        ("doi", "two"),
        ("două", "two"),
        ("trei", "three"),
        ("patru", "four"),
        ("cinci", "five"),
        ("șase", "six"),
        ("șapte", "seven"),
        ("opt", "eight"),
        ("nouă", "nine"),
        ("zece", "ten"),
    ],
    phrases: &[
        ("în urmă", "ago"),
        ("in urma", "ago"),
        ("a doua", "second"),
        ("miezul nopții", "midnight"),
        ("miezul noptii", "midnight"),
    ],
    units: &[("luni", "months")],
    after: &[
        ("viitoare", "next"),
        ("viitor", "next"),
        ("trecută", "last"),
        ("trecuta", "last"),
        ("trecut", "last"),
        ("lucrătoare", "business"),
        ("lucratoare", "business"),
    ],
    ago_prefix: &["acum"],
    duration_ago_prefix: &[],
};

static LETTERS: [&str; 7] = ["L", "Ma", "Mi", "J", "V", "S", "D"];

/// The Romanian table.
pub(super) fn table() -> WordTable {
    let n = |full, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("ianuarie", &["ian"]),
            n("februarie", &["feb"]),
            n("martie", &["mart", "mar"]),
            n("aprilie", &["apr"]),
            n("mai", &["mai"]),
            n("iunie", &["iun"]),
            n("iulie", &["iul"]),
            n("august", &["aug"]),
            n("septembrie", &["sept", "sep"]),
            n("octombrie", &["oct"]),
            n("noiembrie", &["nov", "noi"]),
            n("decembrie", &["dec"]),
        ],
        weekdays: [
            n("luni", &["lun"]),
            n("marți", &["mar", "marti"]),
            n("miercuri", &["mie"]),
            n("joi", &["joi"]),
            n("vineri", &["vin"]),
            n("sâmbătă", &["sâm", "sambata"]),
            n("duminică", &["dum", "duminica"]),
        ],
        extra: Extra {
            weekday_letters: Some(&LETTERS),
            ordinal: OrdinalStyle::Marks("a ", "-a"),
            vocab: Some(&VOCAB),
            ..Extra::default()
        },
    }
}
