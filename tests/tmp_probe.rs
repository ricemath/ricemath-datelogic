use ricemath_datelogic::recurrence::Frequency;
#[test]
fn probe() {
    for t in ["1*6,12:1:1,5:0:0:0","0:0:0:0*12:0:0","0:0:0:0:0*30:0","1*6:1:1:0:0:0","1*6:1:1,5:0:0:0"] {
        println!("{t} -> {:?}", Frequency::parse(t).map(|f| f.text()));
    }
}
