use ricemath_datelogic::text_session::TextSession;
#[test]
fn scratch() {
    for lang in ["English","Romanian","Spanish"] {
        let mut s = TextSession::new();
        let f = |_: &str| Err(ricemath_datelogic::config::FileError::NotFound);
        s.set("Language", lang, &f);
        s.set("NumericDateOrder", "non-US", &f);
        for t in ["17 October 2041 at 5:06 EST","17 octombrie 2041 la 5:06 EST","17 octombrie 2041 la 5:06"] {
            println!("RO {lang} {t} -> {:?}", s.read(t, &[]));
        }
    }
}
