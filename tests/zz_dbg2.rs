#![allow(missing_docs)]
use ricemath_datelogic::config::FileError;
use ricemath_datelogic::text_session::TextSession;
#[test]
fn dbg() {
    let nf = |_: &str| Err(FileError::Missing);
    let cases: &[(&[(&str,&str)], &str, &str)] = &[
        (&[("Language","German"),("NumericDateOrder","non-US")], "", "now"),
        (&[("Language","Dutch"),("NumericDateOrder","non-US")], "", "1st maart 2041"),
        (&[("Language","Spanish"),("NumericDateOrder","non-US")], "", "epoch 1"),
        (&[("PeriodTimeSeparator","1")], "", "10.17.2041"),
        (&[("PeriodTimeSeparator","1")], "", "23.59.60"),
        (&[("PeriodTimeSeparator","1")], "", "2041-10-17 05.06.07.5"),
        (&[], "*Holidays\n4th Thursday in November = Fourth", "Fourth 2041"),
    ];
    for (sets, file, text) in cases {
        let mut s = TextSession::new();
        s.set("FixedClock", "2040-02-28-10:20:30,Etc/UTC", &nf);
        for (k,v) in *sets { s.set(k, v, &nf); }
        if !file.is_empty() { s.load(file, &nf); }
        eprintln!("{text}: {:?}", s.read(text, &[]));
    }
}
