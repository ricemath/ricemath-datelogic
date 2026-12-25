use ricemath_datelogic::zone::period::*;
use ricemath_datelogic::parse_text::*;
use ricemath_datelogic::settings::Context;
use ricemath_datelogic::language::WordTable;
#[test]
fn scratch() {
    for (z, t) in [("Europe/Dublin","1930-01-01 00:00:00"),("America/New_York","1880-06-01 12:00:00"),("Australia/Lord_Howe","2040-01-01 00:00:00"),("America/New_York","2040-06-01 12:00:00"),("Africa/Monrovia","1970-01-01 00:00:00"),("America/New_York","2040-11-04 01:30:00")] {
        let w = epoch_from_fields(&[0]).ok().map(|_|0).unwrap_or(0) + parse_shown(&format!("{t}")).unwrap();
        println!("{z} {t}: {:?}", period_at_wall(z, w, true));
        println!("  {:?}", period_at_wall(z, w, false));
        let mut c = Context::fixed(); c.set("tz", z).unwrap();
        println!("  parsed {:?}", parse_instant(t, &c, &WordTable::english(), &Options::default()));
    }
}
