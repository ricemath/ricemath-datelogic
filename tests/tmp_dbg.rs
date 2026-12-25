use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse::parse_date_text_with;
use ricemath_datelogic::settings::Context;
#[test]
fn dbg() {
    let c = Context::fixed();
    for t in ["2nd Monday in June 2040", "June 11 2040", "3/5"] {
        for r in [[2000, 1, 1], [2004, 1, 1]] {
            let x = parse_date_text_with(t, r, &c, &WordTable::english(), true);
            println!("{t} {r:?} {:?}", x.map(|d| d.date));
        }
    }
}
