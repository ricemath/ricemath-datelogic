//! Spanish words.
//!
//! Sources: Unicode CLDR 49.1.0 `data/cldr-49.1.0/es/ca-gregorian.json` (month and weekday
//! names, formatting, wide and abbreviated) and `dateFields.json` (relative days). The letter
//! forms of the weekdays, the capital first letters, the phrase words (`hace`, `cada`,
//! `siguiente`, number words) and the accent-free forms come from the scenarios.

use super::vocab::Vocab;
use super::{Extra, Names, OrdinalStyle, WordTable};

static VOCAB: Vocab = Vocab {
    words: &[
        ("ayer", "yesterday"),
        ("hoy", "today"),
        ("mañana", "tomorrow"),
        ("manana", "tomorrow"),
        ("anterior", "last"),
        ("último", "last"),
        ("ultimo", "last"),
        ("siguiente", "next"),
        ("próximo", "next"),
        ("proximo", "next"),
        ("segundo", "second"),
        ("de", "of"),
        ("en", "in"),
        ("a", "at"),
        ("cada", "every"),
        ("mediodía", "noon"),
        ("mediodia", "noon"),
        ("medianoche", "midnight"),
        ("días", "days"),
        ("dias", "days"),
        ("semana", "week"),
        ("semanas", "weeks"),
        ("mes", "month"),
        ("meses", "months"),
        ("año", "year"),
        ("años", "years"),
        ("ano", "year"),
        ("anos", "years"),
        ("hora", "hour"),
        ("horas", "hours"),
        ("minuto", "minute"),
        ("minutos", "minutes"),
        ("segundos", "seconds"),
        ("uno", "one"),
        ("una", "one"),
        ("dos", "two"),
        ("tres", "three"),
        ("cuatro", "four"),
        ("cinco", "five"),
        ("seis", "six"),
        ("siete", "seven"),
        ("ocho", "eight"),
        ("nueve", "nine"),
        ("diez", "ten"),
    ],
    phrases: &[],
    units: &[],
    ago_prefix: &["hace"],
    duration_ago_prefix: &[],
};

static LETTERS: [&str; 7] = ["L", "Ma", "Mi", "J", "V", "S", "D"];

/// The Spanish table.
pub(super) fn table() -> WordTable {
    let n = |full, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("Enero", &["Ene"]),
            n("Febrero", &["Feb"]),
            n("Marzo", &["Mar"]),
            n("Abril", &["Abr"]),
            n("Mayo", &["May"]),
            n("Junio", &["Jun"]),
            n("Julio", &["Jul"]),
            n("Agosto", &["Ago"]),
            n("Septiembre", &["Sept", "Sep", "Setiembre"]),
            n("Octubre", &["Oct"]),
            n("Noviembre", &["Nov"]),
            n("Diciembre", &["Dic"]),
        ],
        weekdays: [
            n("Lunes", &["Lun"]),
            n("Martes", &["Mar"]),
            n("Miércoles", &["Mié", "Mie", "Miercoles"]),
            n("Jueves", &["Jue"]),
            n("Viernes", &["Vie"]),
            n("Sábado", &["Sáb", "Sab", "Sabado"]),
            n("Domingo", &["Dom"]),
        ],
        extra: Extra {
            weekday_letters: Some(&LETTERS),
            ordinal: OrdinalStyle::Marks("", "o"),
            vocab: Some(&VOCAB),
            ..Extra::default()
        },
    }
}
