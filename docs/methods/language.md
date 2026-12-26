# Methods: language

Source: `src/language.rs` and `src/language/vocab.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## OrdinalStyle text

Calculates: the text of a day ordinal. A day outside 1 to 31 has no word form and gives the number with a period. The styles are: marks before and after the number, the English suffix rule (`th` for 11 to 13, else `st`, `nd`, `rd` for last digit 1, 2, 3, else `th`), and word lists (for example the 31 Norwegian words).

## WordTable english

Calculates: the English table: 12 month names with short forms (September also `Sept`) and 7 weekday names with short forms, Monday first. The words are typed in the code; no outside source is recorded.

## WordTable selected

Calculates: the table of a language name, or English when the language is not available (decision of the scenarios for Hungarian). Steps: `for_language(name)` or `english()`.

## WordTable for_language

Calculates: the table of a language by its English name or code, ignoring letter case (`-` as `_`). Steps: one `match` on 16 languages, each calls the table of its module. `None` for another language. The names are from the Unicode CLDR 49.1.0 (`ca-gregorian.json`; see docs/SOURCES.md).

## WordTable french

Calculates: the French table. Steps: the table of the French module (as `for_language("french")`).

## WordTable relative_day

Calculates: the English word for a day word of this language (`demain` gives `tomorrow`).
Steps: fold the word; when the table has its own day words and no rewrite and no lexicon, the word is matched to the own day words; the English words `yesterday`, `today`, `tomorrow`, `overmorrow`, `ereyesterday` pass as they are. Any other word is returned unchanged.

## WordTable to_english

Calculates: a phrase of this language as English words for the English phrase grammar (`3 dage siden` gives `3 days ago`).
Steps: a table without a lexicon uses `to_english_phrase`; the English table returns the text. With `names` the month and weekday names become English too. An English keyword of the grammar (`tomorrow`) gives `ParseUnrecognized`: it is not a word of this language.

## WordTable phrases_to_english

Calculates: the text rewritten with English words, for a language that has phrase words.
Steps: no rewrite flag returns the text. Otherwise (1) `rewrite` with the phrase list; (2) a token that is an English key word of the grammar (`FOREIGN`) and not an own phrase word gives `None`; (3) `rewrite` with the orders list; (4) `every N unit` becomes `every <ordinal> <singular unit>`.

## WordTable english_names

Calculates: the text with the month and weekday names of this language changed to English names. Steps: split at white space; a word that is an English key word stays; a word that matches an own month or weekday name becomes the English name; all words are joined by one space.

## WordTable words_to_english

Calculates: the words of a phrase in this language as English words.
Steps: a table with no word list and no date words returns the tokens. Otherwise the word lists of the phrase kind (`Phrase::Date` or duration) map each token; numbers of at most three digits stay; month, weekday and day words stay (the parsers know them); a mapped `pm` form puts the hour before it.

## WordTable ordinal

Calculates: a day number (1 to 53) as this language writes it. Steps: `OrdinalStyle::text` of the table.

## WordTable to_english_phrase

Calculates: a phrase of this language as English words for the English parsers.
Steps: with the rewrite flag: `phrases_to_english`, then `english_names` (`?` when there is no result). Otherwise own month and weekday names, day words, units, number words and connectors become the English ones; a word that the table does not know stays, so the English parser rejects the phrase. An own `ago_before` word first (German `vor 3 Tagen`) puts `ago` at the end.

## WordTable month_of

Calculates: the month number (1 to 12) of a word. Steps: lower-case; the first month whose names match; `None` when none.

## WordTable weekday_of

Calculates: the ISO weekday (1 Monday to 7 Sunday) of a word. Steps: as `month_of` over the weekday names.

## day_ordinal

Calculates: the day of the month with its ordinal in a language (`22nd`). Steps: the day must be 1 to 31; then `WordTable::selected(language).ordinal(day)`. Error: `SetInvalidArguments` outside 1 to 31.

## day_ordinal_of

Calculates: the ordinal text of a number that can be a fraction. Steps: not finite or below 1 is `SetInvalidArguments`; 32 or more gives `Ok(None)`; otherwise the number is cut to its whole part (`1.5` gives 1) and `day_ordinal` is used.

## english_ordinal

Calculates: the English day number with its suffix. Definition: `th` when `day % 100` is 11 to 13; otherwise `st`, `nd`, `rd` for `day % 10` of 1, 2, 3; otherwise `th`.

## WordTable translate

Calculates: a phrase translated into English words by the vocabulary of the table.
Steps: a table without vocabulary returns the phrase itself. Otherwise (1) lower-case tokens; (2) at each position the longest vocabulary phrase is taken; (3) a token of the `ago` prefix words (and, for durations, the duration prefix words) sets `ago`; (4) a token with a digit, `am` or `pm` stays as written; (5) other tokens are looked up in the vocabulary lists (a number word after a number, units, connectors); (6) a token that is not known gives `None`; (7) `ago` is put at the end when set.
