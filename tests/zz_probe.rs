use ricemath_datelogic::language::WordTable;
#[test]
fn probe() {
    let t = WordTable::for_language("French").unwrap();
    println!(
        "{:?} {:?}",
        t.phrases_to_english("demain"),
        t.to_english("demain")
    );
}
