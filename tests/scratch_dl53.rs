use ricemath_datelogic::language::WordTable;
#[test]
fn scratch() {
    for (l, t) in [("Swedish","17 oktober 2041 kl. 5:06 EST"),("Swedish","klockan 12"),("Swedish","förra måndagen"),("Swedish","förra månaden"),("Swedish","första måndagen i oktober 2041"),("Swedish","sista måndagen i oktober 2041"),("Swedish","sista dagen i varje månad"),("Swedish","mandag 14 oktober 2041"),("Swedish","1:a oktober 2041"),("Danish","hver tredje dag"),("Danish","lordag 19 oktober 2041"),("Danish","17. oktober 2041 kl. 5:06 EST")] {
        println!("{l}|{t}| {:?}", WordTable::selected(l).to_english(t, true));
    }
}
