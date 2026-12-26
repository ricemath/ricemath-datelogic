use ricemath_datelogic::config::FileError;
use ricemath_datelogic::text_session::TextSession;
#[test]
fn dbg() {
    let nf = |_: &str| Err(FileError::Missing);
    let mut s = TextSession::new();
    s.set("FixedClock", "2040-02-28-10:20:30,Etc/UTC", &nf);
    s.load("*Holidays\nlast Monday in May = Late May", &nf);
    for t in [
        "last Monday in May",
        "last Monday in May 2000",
        "Late May",
        "Late May 2041",
        "Late May 2040",
    ] {
        eprintln!("{t}: {:?}", s.read(t, &[]));
    }
}
