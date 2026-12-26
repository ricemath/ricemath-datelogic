//! French words. Source: Unicode CLDR 49.1.0, `data/cldr-49.1.0/fr/ca-gregorian.json` (month and
//! weekday names, abbreviated forms). The three-letter output forms, the ordinal endings, the
//! weekday letters, the day periods and the phrase words come from the scenarios
//! `spec/features/languages/phrases.feature` and `spec/features/rendering/language-rendering.feature`.

use super::{Extra, Names, OrdinalStyle, WordTable};

/// The French table.
pub fn table() -> WordTable {
    let n = |full: &str, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("janvier", &["jan", "janv"]),
            n("février", &["fév", "févr"]),
            n("mars", &["mar"]),
            n("avril", &["avr"]),
            n("mai", &["mai"]),
            n("juin", &["juin", "jui"]),
            n("juillet", &["juil"]),
            n("août", &["août"]),
            n("septembre", &["sept", "sep"]),
            n("octobre", &["oct"]),
            n("novembre", &["nov"]),
            n("décembre", &["déc"]),
        ],
        weekdays: [
            n("lundi", &["lun"]),
            n("mardi", &["mar"]),
            n("mercredi", &["mer"]),
            n("jeudi", &["jeu"]),
            n("vendredi", &["ven"]),
            n("samedi", &["sam"]),
            n("dimanche", &["dim"]),
        ],
        extra: Extra {
            yesterday: "hier",
            today: "aujourd’hui",
            tomorrow: "demain",
            noon: "midi",
            hour_mark: "h",
            refuse_ampm: true,
            alone: &[("maintenant", "now")],
            ordinal_marks: &["er", "re", "e", "ère", "ème"],
            ordinal: OrdinalStyle::French,
            letters: ["l", "ma", "me", "j", "v", "s", "d"],
            am: "du matin",
            pm: "du soir",
            phrases: PHRASES,
            rewrite: true,
            orders: ORDERS,
            ..Extra::default()
        },
    }
}

const PHRASES: &[(&str, &str)] = &[
    ("mois dernier", "last month"),
    ("mois prochain", "next month"),
    ("avant hier", "ereyesterday"),
    ("avant-hier", "ereyesterday"),
    ("après demain", "overmorrow"),
    ("de l' après-midi", "pm"),
    ("de l' après midi", "pm"),
    ("de l'", ""),
    ("ouvrables", "business"),
    ("1er", "first"),
    ("la", ""),
    ("le", ""),
    ("l'", ""),
    ("d'", "of"),
    ("il y a", "ago"),
    ("chaque mois", "every month"),
    ("aujourd'hui", "today"),
    ("hier", "yesterday"),
    ("demain", "tomorrow"),
    ("après-demain", "overmorrow"),
    ("du soir", "pm"),
    ("du matin", "am"),
    ("à", "at"),
    ("minuit", "midnight"),
    ("dernier", "last"),
    ("prochain", "next"),
    ("premier", "first"),
    ("deuxième", "second"),
    ("troisième", "third"),
    ("quatrième", "fourth"),
    ("de", "of"),
    ("dans", "in"),
    ("et", ""),
    ("un", "1"),
    ("une", "1"),
    ("trois", "3"),
    ("année", "year"),
    ("années", "years"),
    ("seconde", "second"),
    ("prochaine", "next"),
    ("dernière", "last"),
    ("tous les", "every"),
    ("chaque", "every"),
    ("jours", "days"),
    ("jour", "day"),
    ("semaines", "weeks"),
    ("semaine", "week"),
    ("mois", "months"),
    ("ans", "years"),
    ("an", "year"),
    ("heures", "hours"),
    ("heure", "hour"),
    ("minutes", "minutes"),
    ("secondes", "seconds"),
    ("quatre", "four"),
];

const ORDERS: &[(&str, &str)] = &[("ago $1 $2", "$1 $2 ago"), ("$1 next", "next $1")];
