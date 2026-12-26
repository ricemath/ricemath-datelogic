use ricemath_datelogic::text_session::TextSession;
#[test] fn dbg(){ let mut s=TextSession::new(); let nf=|_:&str|Err(ricemath_datelogic::config::FileError::Missing);
 println!("{}", s.set("FixedClock","2041-10-17-09:00:00,Etc/UTC",&nf)); println!("{}", s.set("Language","Catalan",&nf)); println!("{}", s.set("NumericDateOrder","non-US",&nf));
 println!("{:?}", s.repeat("cada dia","2041-10-30","2041-10-30","2041-11-02"));
 println!("{:?}", s.repeat("every day","2041-10-30","2041-10-30","2041-11-02"));
 println!("{:?}", s.read("2041-10-30",&[])); let t=TextSession::new(); println!("{:?} {:?}", t.read("2041-10-30",&[]), t.repeat("every day","a","2041-10-30","2041-11-02"));}
