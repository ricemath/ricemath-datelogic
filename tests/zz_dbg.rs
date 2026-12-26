//! A repetition text in a language with a word list gives its dates (the words of "now" stay English).
use ricemath_datelogic::config::FileError;
use ricemath_datelogic::text_session::TextSession;

#[test]
fn catalan_repetition_lists_its_dates() {
    let nf = |_: &str| Err(FileError::Missing);
    let mut s = TextSession::new();
    assert!(s.set("FixedClock", "2041-10-17-09:00:00,Etc/UTC", &nf));
    assert!(s.set("Language", "Catalan", &nf));
    let got = s.repeat("cada dia", "2041-10-30", "2041-10-30", "2041-11-02");
    assert_eq!(got.map(|v| v.len()), Some(4));
}
