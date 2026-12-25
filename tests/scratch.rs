use ricemath_datelogic::zone::names::{Arg, ZoneNames};
#[test]
fn s() {
    let n = ZoneNames::new();
    for o in ["+05:30","-14:00","-03:30","+10:30","+14:00","+05:00","-05:00","+00:00"] {
        println!("{o}: {:?}", n.resolve_all(&[Arg::Text(o.into())]));
    }
}
