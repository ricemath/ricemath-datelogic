use ricemath_datelogic::language::WordTable;
#[test] fn t(){ for l in ["French","Italian","Catalan"]{ let w=WordTable::for_language(l).unwrap(); println!("{l}: {:?} {:?} rel={:?}", w.phrases_to_english("demain"), w.to_english_phrase("demain"), w.relative_day("demain")); } }
