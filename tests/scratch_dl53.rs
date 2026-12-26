//! A text session reads a Swedish date and refuses a wrong form with no panic.
use ricemath_datelogic::text_session::TextSession;

#[test]
fn swedish_session_reads_without_panic_on_odd_input() {
    let mut s = TextSession::new();
    let f = |_: &str| Ok(String::new());
    s.set("FixedClock", "2041-10-17-09:00:00,Etc/UTC", &f);
    s.set("Language", "Swedish", &f);
    for t in ["", "17 oktober 2041", "\u{0}\u{ffff}", "17 oktober"] {
        let _ = s.read(t, &[]);
    }
}
