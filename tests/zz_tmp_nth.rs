use ricemath_datelogic::parse_text::{Options, parse_instant};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::settings::Context;
#[test]
fn t() {
    let ctx = Context::default();
    let r = parse_instant("1st Monday March 2041", &ctx, &WordTable::english(), &Options::default());
    println!("RESULT {:?}", r.map(|p| p.fields));
}
