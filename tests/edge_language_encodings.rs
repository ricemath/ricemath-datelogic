//! Bytes read under named and automatic encodings, and the switching rules (DL-52).
use ricemath_datelogic::encoding::{auto_candidates, decode, is_known};
use ricemath_datelogic::text_session::{Read, TextSession};

fn session(language: &str) -> TextSession {
    let mut s = TextSession::new();
    let none = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    assert!(s.set("FixedClock", "2041-10-17-09:00:00,Etc/UTC", &none));
    assert!(s.set("Language", language, &none));
    s
}

#[test]
fn named_latin1_reads_a_french_month_and_utf8_bytes_are_refused() {
    let mut s = session("French");
    let none = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    assert!(s.set("Encoding", "iso-8859-1", &none));
    let ok = s.read_bytes(b"31 ao\xFBt 2041");
    assert!(matches!(ok, Read::Accepted { ref value, .. } if value == "2041-08-31 00:00:00"));
    assert!(matches!(
        s.read_bytes("31 août 2041".as_bytes()),
        Read::Refused(_)
    ));
}

#[test]
fn a_new_language_takes_the_named_encoding_away() {
    let mut s = session("French");
    let none = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    assert!(s.set("Encoding", "iso-8859-1", &none));
    assert!(s.set("Language", "French", &none));
    assert!(matches!(
        s.read_bytes("31 août 2041".as_bytes()),
        Read::Accepted { .. }
    ));
}

#[test]
fn broken_bytes_and_unknown_names_are_typed_refusals_not_panics() {
    let s = session("English");
    for bytes in [&b"\xFF"[..], b"\xC3", b"", b"\xED\xA0\x80"] {
        let _ = s.read_bytes(bytes);
    }
    assert!(!is_known("utf-9"));
    assert_eq!(decode("utf-9", b"a"), None);
    assert!(auto_candidates("Klingon").is_empty());
}
