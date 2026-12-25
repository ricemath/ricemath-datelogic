//! Turkish words. Months and weekdays: Unicode CLDR 49.1.0, `data/cldr-49.1.0/tr/ca-gregorian.json`
//! (formatting names, wide and abbreviated, in lower case). Day words and the number words of
//! the day come from the scenarios.

use super::{Extra, Names, OrdinalStyle, WordTable};

/// The Turkish word table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("ocak", &["oca"]),
            n("şubat", &["şub"]),
            n("mart", &["mar"]),
            n("nisan", &["nis"]),
            n("mayıs", &["may"]),
            n("haziran", &["haz"]),
            n("temmuz", &["tem"]),
            n("ağustos", &["ağu"]),
            n("eylül", &["eyl"]),
            n("ekim", &["eki"]),
            n("kasım", &["kas"]),
            n("aralık", &["ara"]),
        ],
        weekdays: [
            n("pazartesi", &["pzt"]),
            n("salı", &["sal"]),
            n("çarşamba", &["çar"]),
            n("perşembe", &["per"]),
            n("cuma", &["cum"]),
            n("cumartesi", &["cmt"]),
            n("pazar", &["paz"]),
        ],
        extra: Extra {
            yesterday: "dün",
            today: "bugün",
            tomorrow: "yarın",
            date_words: &[("saat", "at"), ("yarım", "12:30")],
            words: &[
                ("geçen", "ago"),
                ("gelecek", "next"),
                ("son", "last"),
                ("her", "every"),
                ("gece yarısı", "midnight"),
                ("hafta", "week"),
                ("ay", "month"),
                ("yıl", "year"),
                ("saat", "hours"),
                ("dakika", "minutes"),
                ("saniye", "seconds"),
                ("dört", "four"),
            ],
            noon: "öğlen",
            ordinal_dot: true,
            weekday_letters: ["Pt", "Sa", "Ç", "Pr", "Cu", "Ct", "P"],
            am: "ögleden önce",
            pm: "öğleden sonra",
            ordinal: OrdinalStyle::TurkishWords,
            ..Extra::default()
        },
    }
}

/// The day number in words, `bir` to `otuz bir`. `None` outside 1 to 31.
pub fn ordinal(day: i64) -> Option<String> {
    const ONES: [&str; 10] = [
        "", "bir", "iki", "üç", "dört", "beş", "altı", "yedi", "sekiz", "dokuz",
    ];
    let tens = match day {
        1..=9 => "",
        10..=19 => "on",
        20..=29 => "yirmi",
        30..=31 => "otuz",
        _ => return None,
    };
    let ones = ONES.get(usize::try_from(day % 10).ok()?)?;
    Some(match (tens.is_empty(), ones.is_empty()) {
        (true, _) => (*ones).to_owned(),
        (false, true) => tens.to_owned(),
        (false, false) => format!("{tens} {ones}"),
    })
}

#[cfg(test)]
mod tests {
    use super::ordinal;

    #[test]
    fn day_words_follow_the_scenarios() {
        assert_eq!(ordinal(1).as_deref(), Some("bir"));
        assert_eq!(ordinal(3).as_deref(), Some("üç"));
        assert_eq!(ordinal(10).as_deref(), Some("on"));
        assert_eq!(ordinal(30).as_deref(), Some("otuz"));
        assert_eq!(ordinal(31).as_deref(), Some("otuz bir"));
        assert_eq!(ordinal(0), None);
        assert_eq!(ordinal(32), None);
    }
}
