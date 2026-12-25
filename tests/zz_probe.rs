//! Word tables of the languages must not panic on odd input.
use ricemath_datelogic::language::WordTable;

#[test]
fn odd_input_gives_text_and_no_panic() {
    for language in ["French", "Catalan", "Italian"] {
        let table = WordTable::for_language(language).expect("language exists");
        for input in [
            "",
            " ",
            "\u{0}",
            "à",
            "il y a",
            "ago ago",
            "99999999999999999999 jours",
        ] {
            let _ = table.to_english(input, false).ok();
            let _ = table.phrases_to_english(input);
        }
    }
}
