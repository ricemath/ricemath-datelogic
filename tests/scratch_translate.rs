use ricemath_datelogic::language::{PhraseKind, WordTable};
#[test]
fn scratch() {
    let ro = ["astazi","maine","acum","peste 3 zile","acum 5 ore","peste 6 luni","acum 1 an","acum un an","lunea viitoare","luni trecută","săptămâna viitoare","luna trecută","anul viitor","în fiecare zi","la fiecare 3 zile","la ora 5:06","ora 17.06","5:06 dimineața","5:06 după-amiaza","30 noi 2041","17 octombrie 2041 la 5:06"];
    let t = WordTable::selected("Romanian");
    for p in ro { println!("RO {p:?} -> {:?}", t.translate(p, PhraseKind::Date)); }
    for p in ["2 zile și 3 ore","5 zile lucrătoare","acum 3 zile","peste 3 zile"] { println!("ROD {p:?} -> {:?}", t.translate(p, PhraseKind::Duration)); }
}
