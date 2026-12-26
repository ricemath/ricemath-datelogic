//! Phrase words of a language and their translation into the English phrase words that the
//! parsers know.
//!
//! A [`Vocab`] is plain data. [`WordTable::translate`] replaces each word of a phrase by its
//! English word. A word that is not in the vocabulary (and is no month name, weekday name or
//! number) makes the whole phrase fail, so a phrase that a language does not know is rejected.

use super::WordTable;

/// The kind of phrase that is translated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhraseKind {
    /// A date, a time of day or a frequency.
    Date,
    /// A duration.
    Duration,
}

/// The phrase words of one language. All texts are lowercase.
#[derive(Debug, PartialEq, Eq)]
pub struct Vocab {
    /// Single words and their English word.
    pub words: &'static [(&'static str, &'static str)],
    /// Words of two or more words (separated by one space) and their English word. These are
    /// tried before the single words, the longest first.
    pub phrases: &'static [(&'static str, &'static str)],
    /// Words that only count directly after a number (a word that is also a weekday, for
    /// example Romanian `luni`: months after a number, Monday elsewhere).
    pub units: &'static [(&'static str, &'static str)],
    /// Words that follow the word they belong to and are put before it in English
    /// (`lunes pasado` is `last monday`).
    pub after: &'static [(&'static str, &'static str)],
    /// Words that move to the end of a date phrase as `ago` (`hace 3 días`).
    pub ago_prefix: &'static [&'static str],
    /// The same for a duration, in addition to `ago_prefix`.
    pub duration_ago_prefix: &'static [&'static str],
}

const NUMBER_WORDS: [&str; 10] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

fn is_number(token: &str) -> bool {
    token.chars().next().is_some_and(|c| c.is_ascii_digit()) || NUMBER_WORDS.contains(&token)
}

fn lookup(list: &[(&str, &'static str)], word: &str) -> Option<&'static str> {
    list.iter().find(|(own, _)| *own == word).map(|(_, e)| *e)
}

impl WordTable {
    /// The phrase translated into English words, or `None` when a word is not known. A table
    /// without a vocabulary (English and the languages of other tasks) gives the phrase itself.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/language.md#wordtable-translate` (algorithm).
    /// - Sources: none needed; see the method section.
    /// - Gap: algorithm set by the scenarios; no published source; method section describes the code only
    pub fn translate(&self, phrase: &str, kind: PhraseKind) -> Option<String> {
        let Some(vocab) = self.extra.vocab else {
            return Some(phrase.to_owned());
        };
        let english = WordTable::english();
        let composed = compose(phrase);
        let tokens: Vec<String> = composed.split_whitespace().map(str::to_lowercase).collect();
        let originals: Vec<&str> = composed.split_whitespace().collect();
        let mut out: Vec<String> = Vec::with_capacity(tokens.len() + 1);
        let mut ago = false;
        let mut hour_mark = false;
        let mut i = 0;
        while i < tokens.len() {
            if let Some((len, text)) = longest_phrase(vocab, &tokens[i..]) {
                out.push(text.to_owned());
                i += len;
                continue;
            }
            let token = tokens[i].as_str();
            // `epoch 1` is the same in every language: the word is not a word of the language.
            if token == "epoch"
                && i == 0
                && tokens.len() == 2
                && tokens[1].bytes().all(|b| b.is_ascii_digit())
            {
                out.push(token.to_owned());
                i += 1;
                continue;
            }
            let bare = token.trim_end_matches(['.', ',']);
            let after_number = out.last().is_some_and(|last| is_number(last));
            if (tokens.len() > 1 && vocab.ago_prefix.contains(&token))
                || (kind == PhraseKind::Duration && vocab.duration_ago_prefix.contains(&token))
            {
                ago = true;
            } else if token.chars().any(|c| c.is_ascii_digit()) || token == "am" || token == "pm" {
                let mut text = digits_of(originals[i]);
                // After an hour word a period separates hours and minutes (`ora 17.06`).
                if hour_mark && text.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
                    text = text.replace('.', ":");
                }
                out.push(text);
            } else if let Some(word) = lookup(vocab.after, bare).filter(|_| !out.is_empty()) {
                let at = out.len() - 1;
                out.insert(at, word.to_owned());
            } else if let Some(word) = after_number.then(|| lookup(vocab.units, bare)).flatten() {
                out.push(word.to_owned());
            } else if let Some(month) = after_number.then(|| self.month_of(bare)).flatten() {
                out.push(name_of(&english, month, true)?);
            } else if let Some(word) = lookup(vocab.words, bare) {
                // `de` before a number or between a day number and a month is not written in
                // English: `31 de enero de 2041` is `31 january 2041`.
                if word == "of" {
                    let next = tokens.get(i + 1).map(String::as_str).unwrap_or("");
                    let digit = next.chars().next().is_some_and(|c| c.is_ascii_digit());
                    let month = after_number && self.month_of(next.trim_end_matches('.')).is_some();
                    if digit || month {
                        i += 1;
                        continue;
                    }
                }
                if word == "hour-mark" {
                    hour_mark = true;
                    i += 1;
                    continue;
                }
                // `2 días y 3 horas` is `2 days 3 hours` in a duration.
                if word == "and" && kind == PhraseKind::Duration {
                    i += 1;
                    continue;
                }
                if !word.is_empty() {
                    out.push(word.to_owned());
                }
            } else if let Some(day) = self.weekday_of(bare) {
                out.push(name_of(&english, day, false)?);
            } else if is_zone_abbreviation(originals[i]) {
                out.push(originals[i].to_owned());
            } else {
                let month = self.month_of(bare)?;
                out.push(name_of(&english, month, true)?);
            }
            i += 1;
        }
        // `in every day`, `at every 3 days`: the linking word before `every` is not English.
        if let Some(at) = out.iter().position(|w| w == "every") {
            if at == 1 && (out[0] == "in" || out[0] == "at") {
                out.remove(0);
            }
        }
        if ago {
            out.push("ago".to_owned());
        }
        Some(out.join(" "))
    }
}

/// The text with each letter and the combining mark after it joined into one letter
/// (`c` and U+0327 give `ç`), as Unicode canonical equivalence says.
fn compose(text: &str) -> String {
    const PAIRS: [(char, char, char); 22] = [
        ('c', '\u{327}', 'ç'),
        ('C', '\u{327}', 'Ç'),
        ('a', '\u{301}', 'á'),
        ('e', '\u{301}', 'é'),
        ('i', '\u{301}', 'í'),
        ('o', '\u{301}', 'ó'),
        ('u', '\u{301}', 'ú'),
        ('a', '\u{300}', 'à'),
        ('a', '\u{302}', 'â'),
        ('e', '\u{302}', 'ê'),
        ('o', '\u{302}', 'ô'),
        ('i', '\u{302}', 'î'),
        ('a', '\u{303}', 'ã'),
        ('o', '\u{303}', 'õ'),
        ('a', '\u{306}', 'ă'),
        ('s', '\u{326}', 'ș'),
        ('t', '\u{326}', 'ț'),
        ('s', '\u{327}', 'ş'),
        ('t', '\u{327}', 'ţ'),
        ('n', '\u{303}', 'ñ'),
        ('u', '\u{308}', 'ü'),
        ('A', '\u{301}', 'Á'),
    ];
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let joined = out
            .chars()
            .last()
            .and_then(|last| PAIRS.iter().find(|(b, m, _)| *b == last && *m == c));
        if let Some((_, _, letter)) = joined {
            out.pop();
            out.push(*letter);
        } else {
            out.push(c);
        }
    }
    out
}

/// A token with digits as the English parsers read it: an ordinal mark after the digits is
/// dropped (`1º`) and a letter `h` between two digit groups is a colon (`17h06`).
fn digits_of(token: &str) -> String {
    let bare = token.trim_end_matches(['º', 'ª', '°']);
    // `17h` is `17:00`.
    if let Some(hours) = bare.strip_suffix('h') {
        if !hours.is_empty() && hours.bytes().all(|b| b.is_ascii_digit()) {
            return format!("{hours}:00");
        }
    }
    let mut parts = bare.splitn(2, 'h');
    if let (Some(hours), Some(minutes)) = (parts.next(), parts.next()) {
        let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        if digits(hours) && digits(minutes) {
            return format!("{hours}:{minutes}");
        }
    }
    bare.to_owned()
}

/// A zone abbreviation as written (`EST`, `UTC`): two to five capital ASCII letters.
fn is_zone_abbreviation(token: &str) -> bool {
    (2..=5).contains(&token.len()) && token.bytes().all(|b| b.is_ascii_uppercase())
}

fn longest_phrase(vocab: &Vocab, tokens: &[String]) -> Option<(usize, &'static str)> {
    let mut best: Option<(usize, &'static str)> = None;
    for (own, english) in vocab.phrases {
        let count = own.split(' ').count();
        if count > tokens.len() || best.is_some_and(|(len, _)| len >= count) {
            continue;
        }
        if own.split(' ').zip(tokens).all(|(a, b)| a == b) {
            best = Some((count, english));
        }
    }
    best
}

fn name_of(english: &WordTable, number: i64, month: bool) -> Option<String> {
    let index = usize::try_from(number - 1).ok()?;
    let names = if month {
        english.months.get(index)?
    } else {
        english.weekdays.get(index)?
    };
    Some(names.full.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_and_unknown_languages_keep_the_phrase() {
        let table = WordTable::english();
        assert_eq!(
            table.translate("in 3 days", PhraseKind::Date).as_deref(),
            Some("in 3 days")
        );
    }

    #[test]
    fn spanish_phrases_become_english() {
        let table = WordTable::selected("Spanish");
        let date = |p| table.translate(p, PhraseKind::Date);
        assert_eq!(date("hace 3 días").as_deref(), Some("3 days ago"));
        assert_eq!(
            date("segundo martes de junio 2040").as_deref(),
            Some("second tuesday of june 2040")
        );
        assert_eq!(date("tomorrow"), None);
        assert_eq!(date(""), Some(String::new()));
        assert_eq!(date("cada día").as_deref(), Some("every day"));
    }

    #[test]
    fn portuguese_a_depends_on_the_kind() {
        let table = WordTable::selected("Portuguese");
        assert_eq!(
            table.translate("a 5 dias", PhraseKind::Date).as_deref(),
            Some("in 5 days")
        );
        assert_eq!(
            table.translate("a 5 dias", PhraseKind::Duration).as_deref(),
            Some("5 days ago")
        );
    }

    #[test]
    fn romanian_luni_is_a_month_after_a_number_and_monday_elsewhere() {
        let table = WordTable::selected("Romanian");
        assert_eq!(
            table
                .translate("1 an 6 luni", PhraseKind::Duration)
                .as_deref(),
            Some("1 year 6 months")
        );
        assert_eq!(
            table.translate("ultima luni", PhraseKind::Date).as_deref(),
            Some("last monday")
        );
    }

    #[test]
    fn romanian_hour_word_makes_a_period_a_colon_and_every_loses_its_preposition() {
        let table = WordTable::selected("Romanian");
        let date = |p| table.translate(p, PhraseKind::Date);
        assert_eq!(date("ora 17.06").as_deref(), Some("17:06"));
        assert_eq!(date("la fiecare 3 zile").as_deref(), Some("every 3 days"));
        assert_eq!(date("acum").as_deref(), Some("now"));
        assert_eq!(date("acum 5 ore").as_deref(), Some("5 hours ago"));
        assert_eq!(date("luni viitoare").as_deref(), Some("next monday"));
    }

    #[test]
    fn a_duration_drops_and_and_a_combining_mark_joins_its_letter() {
        let ro = WordTable::selected("Romanian");
        assert_eq!(
            ro.translate("2 zile și 3 ore", PhraseKind::Duration)
                .as_deref(),
            Some("2 days 3 hours")
        );
        let pt = WordTable::selected("Portuguese");
        assert_eq!(
            pt.translate("31 marc\u{327}o 2041", PhraseKind::Date)
                .as_deref(),
            Some("31 march 2041")
        );
        assert_eq!(
            pt.translate("17h", PhraseKind::Date).as_deref(),
            Some("17:00")
        );
    }

    #[test]
    fn unknown_words_and_odd_input_give_none_and_no_panic() {
        let pt = WordTable::selected("Portuguese");
        assert_eq!(pt.translate("xyzzy \u{327}", PhraseKind::Date), None);
        assert_eq!(pt.translate("\u{327}", PhraseKind::Duration), None);
        assert_eq!(pt.translate("h", PhraseKind::Date), None);
    }
}
