use ricemath_datelogic::text_session::TextSession;
fn sess(lang: &str) -> TextSession {
    let mut s = TextSession::new();
    let none = |_: &str| Err(ricemath_datelogic::config::FileError::Missing);
    s.set("FixedClock", "2041-10-17-09:00:00,Etc/UTC", &none);
    s.set("Language", lang, &none);
    s.set("NumericDateOrder", "non-US", &none);
    s
}
#[test]
fn probe() {
    for (lang, cases) in [("Dutch", include_str!("probe_nl.txt")), ("Finnish", include_str!("probe_fi.txt"))] {
        let s = sess(lang);
        for line in cases.lines() {
            let p: Vec<&str> = line.split('|').collect();
            let out = match p[0] {
                "r" => format!("{:?}", s.read(p[1], &[])),
                "t" => format!("{:?}", s.read_onto(p[2], p[1], true)),
                "d" => format!("{:?}", s.duration(p[1], &[])),
                "p" => format!("{:?}", s.repeat(p[1], p[2], p[3])),
                "w" => format!("{:?}", s.write(p[2], &[p[1]])),
                _ => String::new(),
            };
            println!("{line} => {out}");
        }
    }
}
