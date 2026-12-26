//! Tests of the native Dutch and Finnish wording of dates, times and lengths of time (DL-54).

use ricemath_datelogic::language::{Phrase, WordTable};

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn dutch(text: &str, phrase: Phrase) -> String {
    let table = WordTable::for_language("Dutch").expect("dutch");
    table.words_to_english(&words(text), phrase).join(" ")
}

fn finnish(text: &str, phrase: Phrase) -> String {
    let table = WordTable::for_language("Finnish").expect("finnish");
    table.words_to_english(&words(text), phrase).join(" ")
}

#[test]
fn dutch_hour_word_after_a_clock_time_is_dropped() {
    assert_eq!(dutch("om 5:06 uur", Phrase::Date), "at 5:06");
    assert_eq!(dutch("17.06 uur", Phrase::Date), "17:06");
}

#[test]
fn dutch_hour_word_in_a_length_of_time_stays_hours() {
    assert_eq!(dutch("5 uur geleden", Phrase::Date), "5 hours ago");
    assert_eq!(dutch("over 5 uur", Phrase::Date), "in 5 hours");
}

#[test]
fn dutch_day_suffix_is_dropped_and_other_suffixes_stay() {
    assert_eq!(dutch("1e oktober 2041", Phrase::Date), "1 oktober 2041");
    assert_eq!(dutch("1x oktober 2041", Phrase::Date), "1x oktober 2041");
}

#[test]
fn finnish_clock_prefix_reads_a_period_time() {
    assert_eq!(finnish("klo 17.06", Phrase::Date), "at 17:06");
}

#[test]
fn finnish_last_day_of_every_month_is_a_frequency() {
    assert_eq!(
        finnish("joka kuukauden viimeinen päivä", Phrase::Frequency),
        "last day of every month"
    );
}

#[test]
fn odd_input_gives_text_and_no_panic() {
    for text in [
        "",
        ".",
        "uur",
        "klo",
        "99999999999999999999e",
        "\u{0}",
        "'s",
        "é.é",
    ] {
        for phrase in [Phrase::Date, Phrase::Duration, Phrase::Frequency] {
            let _ = dutch(text, phrase);
            let _ = finnish(text, phrase);
        }
    }
}
