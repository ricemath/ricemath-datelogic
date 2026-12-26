//! Portuguese words.
//!
//! Sources: Unicode CLDR 49.1.0 `data/cldr-49.1.0/pt/ca-gregorian.json` (month and weekday
//! names, formatting, wide and abbreviated) and `dateFields.json` (relative days). The short
//! weekday names `segunda`, `terça`, `quarta`, `quinta` and `sexta` (CLDR has `-feira` forms),
//! the capital first letters of months, the letter forms of the weekdays, the phrase words
//! (`cada`, `próxima`, `a`, `à`, number words) and the accent-free forms come from the
//! scenarios.

use super::vocab::Vocab;
use super::{Extra, Names, OrdinalStyle, WordTable};

static VOCAB: Vocab = Vocab {
    words: &[
        ("ontem", "yesterday"),
        ("hoje", "today"),
        ("amanhã", "tomorrow"),
        ("amanha", "tomorrow"),
        ("ultima", "last"),
        ("última", "last"),
        ("ultimo", "last"),
        ("último", "last"),
        ("primeira", "first"),
        ("primeiro", "first"),
        ("próximo", "next"),
        ("proximo", "next"),
        ("agora", "now"),
        ("anteontem", "ereyesterday"),
        ("de", "of"),
        ("e", "and"),
        ("próxima", "next"),
        ("proxima", "next"),
        ("em", "in"),
        ("a", "in"),
        ("às", "at"),
        ("as", "at"),
        ("meia-noite", "midnight"),
        ("meio-dia", "noon"),
        ("cada", "every"),
        ("dia", "day"),
        ("dias", "days"),
        ("semana", "week"),
        ("semanas", "weeks"),
        ("mês", "month"),
        ("mes", "month"),
        ("meses", "months"),
        ("ano", "year"),
        ("anos", "years"),
        ("hora", "hour"),
        ("horas", "hours"),
        ("minuto", "minute"),
        ("minutos", "minutes"),
        ("segundos", "seconds"),
        ("um", "one"),
        ("uma", "one"),
        ("dois", "two"),
        ("duas", "two"),
        ("três", "three"),
        ("tres", "three"),
        ("quatro", "four"),
        ("cinco", "five"),
        ("seis", "six"),
        ("sete", "seven"),
        ("oito", "eight"),
        ("nove", "nine"),
        ("dez", "ten"),
    ],
    phrases: &[
        ("depois de amanhã", "overmorrow"),
        ("depois de amanha", "overmorrow"),
        ("ao meio-dia", "noon"),
        ("à meia-noite", "midnight"),
        ("da manhã", "am"),
        ("da manha", "am"),
        ("da tarde", "pm"),
        ("da noite", "pm"),
    ],
    units: &[("segundo", "second")],
    after: &[("passado", "last"), ("passada", "last")],
    ago_prefix: &["à", "há", "ha"],
    duration_ago_prefix: &["a"],
};

static LETTERS: [&str; 7] = ["Sg", "T", "Qa", "Qi", "Sx", "Sa", "D"];

/// The Portuguese table.
pub(super) fn table() -> WordTable {
    let n = |full, short: &[&str]| Names::new(full, short);
    WordTable {
        months: [
            n("Janeiro", &["Jan"]),
            n("Fevereiro", &["Fev"]),
            n("Março", &["Mar", "Marco"]),
            n("Abril", &["Abr"]),
            n("Maio", &["Mai"]),
            n("Junho", &["Jun"]),
            n("Julho", &["Jul"]),
            n("Agosto", &["Ago"]),
            n("Setembro", &["Set"]),
            n("Outubro", &["Out"]),
            n("Novembro", &["Nov"]),
            n("Dezembro", &["Dez"]),
        ],
        weekdays: [
            n("segunda", &["seg", "segunda-feira"]),
            n("terça", &["ter", "terca", "terça-feira", "terca-feira"]),
            n("quarta", &["qua", "quarta-feira"]),
            n("quinta", &["qui", "quinta-feira"]),
            n("sexta", &["sex", "sexta-feira"]),
            n("sábado", &["sáb", "sab", "sabado"]),
            n("domingo", &["dom"]),
        ],
        extra: Extra {
            weekday_letters: Some(&LETTERS),
            ordinal: OrdinalStyle::Marks("", "º"),
            vocab: Some(&VOCAB),
            ..Extra::default()
        },
    }
}
