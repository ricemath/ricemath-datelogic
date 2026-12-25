//! Russian words. Months and weekdays: Unicode CLDR 49.1.0, `data/cldr-49.1.0/ru/ca-gregorian.json`
//! (formatting names: genitive months, wide, and abbreviated without the final period). Day
//! words and the plain day number come from the scenarios.

use super::{Extra, Names, OrdinalStyle, WordTable};

/// The Russian word table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("января", &["янв"]),
            n("февраля", &["фев", "февр"]),
            n("марта", &["мрт", "мар"]),
            n("апреля", &["апр"]),
            n("мая", &["май"]),
            n("июня", &["июн"]),
            n("июля", &["июл"]),
            n("августа", &["авг"]),
            n("сентября", &["сен", "сент"]),
            n("октября", &["окт"]),
            n("ноября", &["ноя", "нояб"]),
            n("декабря", &["дек"]),
        ],
        weekdays: [
            n("понедельник", &["пн", "пнд"]),
            n("вторник", &["вт", "втр"]),
            n("среда", &["ср", "срд"]),
            n("четверг", &["чт", "чтв"]),
            n("пятница", &["пт", "птн"]),
            n("суббота", &["сб", "сбт"]),
            n("воскресенье", &["вс", "вск"]),
        ],
        extra: Extra {
            yesterday: "вчера",
            today: "сегодня",
            tomorrow: "завтра",
            noon: "полдень",
            hour_mark: "ч",
            year_mark: "г",
            weekday_letters: ["пн", "вт", "ср", "чт", "пт", "сб", "вс"],
            am: "ДП",
            pm: "ПП",
            ordinal: OrdinalStyle::Plain,
            ..Extra::default()
        },
    }
}

/// The plain day number.
pub fn ordinal(day: i64) -> String {
    day.to_string()
}
