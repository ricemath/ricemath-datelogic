//! English text sessions refuse a numbered weekday written with an ordinal word.
use ricemath_datelogic::text_session::{Read, TextSession};

#[test]
fn english_session_refuses_first_monday_march() {
    let session = TextSession::new();
    assert!(matches!(
        session.read("1st Monday March 2041", &[]),
        Read::Refused(_)
    ));
}
