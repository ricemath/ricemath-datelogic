use ricemath_datelogic::text_session::TextSession;
#[test]
fn scratch() {
    let mut s = TextSession::new();
    for t in ["17 October 2041 at 5:06 EST","17 October 2041 5:06 EST","17 October 2041 5:06"] { println!("|{t}| {:?}", s.read(t, &[])); }
    s.set("Language", "Swedish", &|_| Ok(String::new()));
    for t in ["17 oktober 2041 5:06","17 oktober 2041 5:06 UTC","17 oktober 2041 5:06:00 UTC","2041-10-17 5:06 EST","17 oktober 2041 kl. 5:06"] {
        println!("|{t}| {:?}", s.read(t, &[]));
    }
}
