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
            n("понедельник", &["пнд", "пн"]),
            n("вторник", &["втр", "вт"]),
            n("среда", &["срд", "ср"]),
            n("четверг", &["чтв", "чт"]),
            n("пятница", &["птн", "пт"]),
            n("суббота", &["сбт", "сб"]),
            n("воскресенье", &["вск", "вс"]),
        ],
        extra: Extra {
            yesterday: "вчера",
            today: "сегодня",
            tomorrow: "завтра",
            day_after_tomorrow: "послезавтра",
            day_before_yesterday: "позавчера",
            pm_unit: "дня",
            date_words: &[("в", "at"), ("вечера", "pm")],
            words: &[
                ("предыдущий", "last"),
                ("прошлый", "last"),
                ("последний", "last"),
                ("следующий", "next"),
                ("вперед", "in"),
                ("назад", "ago"),
                ("на", ""),
                ("позже", "from now"),
                ("полночь", "midnight"),
                ("каждый", "every"),
                ("день", "day"),
                ("дня", "days"),
                ("дней", "days"),
                ("час", "hour"),
                ("часа", "hours"),
                ("часов", "hours"),
                ("неделя", "week"),
                ("недели", "weeks"),
                ("недель", "weeks"),
                ("месяц", "month"),
                ("месяца", "months"),
                ("месяцев", "months"),
                ("год", "year"),
                ("года", "years"),
                ("лет", "years"),
                ("минута", "minute"),
                ("минуты", "minutes"),
                ("минут", "minutes"),
                ("секунда", "second"),
                ("секунды", "seconds"),
                ("секунд", "seconds"),
                ("четыре", "four"),
            ],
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
