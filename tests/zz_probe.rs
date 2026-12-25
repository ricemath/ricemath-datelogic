use ricemath_datelogic::language::WordTable;
#[test]
fn probe(){
    for (l,ps) in [("French",vec!["à 17h45","minuit","midi","à 5:15 du soir","il y a 5 jours","quatre heures 30 minutes","1 an 6 mois"]),("Catalan",vec!["3 dies 4 hores","2 setmanes","quatre hores trenta minuts","45 segons","fa 5 dies"])] {
        let t=WordTable::for_language(l).unwrap();
        for p in ps { println!("{l}: {p} => {:?}", t.to_english(p)); }
    }
}
