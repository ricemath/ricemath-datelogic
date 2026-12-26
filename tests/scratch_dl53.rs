use ricemath_datelogic::text_session::TextSession;
#[test]
fn scratch() {
    let mut s = TextSession::new();
    let f = |_: &str| Ok(String::new());
    s.set("FixedClock", "2041-10-17-09:00:00,Etc/UTC", &f);
    s.set("NumericDateOrder", "non-US", &f);
    for t in [
        "17 October 2041 at 5:06 EST",
        "17 October 2041 5:06 EST",
        "17 October 2041 at 5:06 UTC",
    ] {
        println!("|{t}| {:?}", s.read(t, &[]));
    }
    s.set("Language", "Catalan", &f);
    for t in ["17 de octubre de 2041 a les 5:06 EST"] {
        println!("|{t}| {:?}", s.read(t, &[]));
    }
}
