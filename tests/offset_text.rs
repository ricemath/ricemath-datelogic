use ricemath_datelogic::zone::names::{Arg, ZoneNames};
#[test]
fn s() {
    let n = ZoneNames::new();
    let feb = vec![2040, 2, 29, 12, 34, 56];
    let nov = vec![2040, 11, 4, 1, 30, 0];
    for (o, d) in [
        ("-05:00", &feb),
        ("+05:30", &feb),
        ("-03:30", &feb),
        ("+00:00", &feb),
        ("+10:30", &feb),
        ("-05:00", &nov),
        ("-04:00", &nov),
        ("+05:00", &feb),
    ] {
        let r = n.resolve_all(&[Arg::Text(o.into()), Arg::Numbers(d.clone())]);
        let s = format!("{r:?}");
        println!("{o} {}: {}", d[1], &s[..s.len().min(200)]);
    }
}
