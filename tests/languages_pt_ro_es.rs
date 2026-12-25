//! Words, ordinals and phrase translation of Portuguese, Romanian and Spanish.

use ricemath_datelogic::language::{PhraseKind, WordTable, day_ordinal};

#[test]
fn ordinals_have_the_marks_of_each_language() {
    assert_eq!(day_ordinal("Portuguese", 5).unwrap(), "5º");
    assert_eq!(day_ordinal("Spanish", 31).unwrap(), "31o");
    assert_eq!(day_ordinal("Romanian", 1).unwrap(), "a 1-a");
    assert_eq!(day_ordinal("English", 22).unwrap(), "22nd");
}

#[test]
fn a_day_outside_1_to_31_is_a_typed_error_in_each_language() {
    for language in ["Portuguese", "Romanian", "Spanish"] {
        for day in [0, -1, 32, i64::MAX, i64::MIN] {
            assert!(day_ordinal(language, day).is_err(), "{language} {day}");
        }
    }
}

#[test]
fn names_give_numbers_with_and_without_accents() {
    let spanish = WordTable::selected("spanish");
    assert_eq!(spanish.weekday_of("MIÉRCOLES"), Some(3));
    assert_eq!(spanish.weekday_of("miercoles"), Some(3));
    let portuguese = WordTable::selected("Portuguese");
    assert_eq!(portuguese.month_of("março"), Some(3));
    assert_eq!(portuguese.weekday_of("quarta-feira"), Some(3));
    let romanian = WordTable::selected("Romanian");
    assert_eq!(romanian.month_of("mart"), Some(3));
    assert_eq!(romanian.weekday_of("duminică"), Some(7));
}

#[test]
fn a_phrase_with_an_unknown_word_is_not_translated() {
    for language in ["Portuguese", "Romanian", "Spanish"] {
        let table = WordTable::selected(language);
        for phrase in ["tomorrow", "zzz 3 days", "\u{0}", "💥"] {
            assert_eq!(table.translate(phrase, PhraseKind::Date), None, "{phrase}");
            assert_eq!(table.translate(phrase, PhraseKind::Duration), None);
        }
        assert_eq!(table.translate("", PhraseKind::Date), Some(String::new()));
    }
}

#[test]
fn phrases_become_english_words() {
    let romanian = WordTable::selected("Romanian");
    assert_eq!(
        romanian
            .translate("3 zile în urmă", PhraseKind::Date)
            .as_deref(),
        Some("3 days ago")
    );
    assert_eq!(
        romanian
            .translate("a doua marți din iunie 2040", PhraseKind::Date)
            .as_deref(),
        Some("second tuesday of june 2040")
    );
    let portuguese = WordTable::selected("Portuguese");
    assert_eq!(
        portuguese
            .translate("à 2 semanas", PhraseKind::Date)
            .as_deref(),
        Some("2 weeks ago")
    );
    assert_eq!(
        portuguese.translate("segundo terça de junho 2040", PhraseKind::Date),
        None
    );
}
