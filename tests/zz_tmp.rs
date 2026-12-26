use ricemath_datelogic::text_session::TextSession;
#[test]
fn t(){ let mut s=TextSession::new(); let f=|_:&str|Err(ricemath_datelogic::config::FileError::NotFound);
 println!("{}", s.set("Language","German",&f));
 println!("{:?} {:?}", s.duration("3 jours",&[]), s.duration("3 Tage",&[]));
 println!("{:?}", s.repeat("jeden Tag","","2041-10-30","2041-10-31"));
 let mut s=TextSession::new(); s.set("Language","French",&f); s.set("Language","German",&f);
 println!("{:?} {:?}", s.duration("3 jours",&[]), s.duration("3 Tage",&[]));
}
