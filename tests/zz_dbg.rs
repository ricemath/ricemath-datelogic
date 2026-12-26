#[test]
fn dbg() {
    let z = ricemath_datelogic::zone::data::all_zones();
    for x in z { if x.types.iter().any(|t| t.abbr=="CET" && t.utoff==7200) { println!("ZZ {}", x.name); } }
}
