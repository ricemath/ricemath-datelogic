# Sources of the data

## Time zones

- `data/tzdb-2026c/`: files of the IANA time zone database, release 2026c. Not changed.
- From `https://data.iana.org/time-zones/releases/tzdata2026c.tar.gz`, SHA-256
  `e4a178a4477f3d0ea77cc31828ff72aa38feff8d61aa13e7e99e142e9d902be4`.
- Licence: public domain (`data/tzdb-2026c/LICENSE`).

## Languages

- `data/cldr-49.1.0/`: files of the Unicode CLDR, JSON release 49.1.0. Not changed. Each language has
  `ca-gregorian.json` (months, weekdays, day periods), `dateFields.json` (relative words and units) and
  `rbnf.json` (number words and ordinals).
- From `https://github.com/unicode-org/cldr-json`, tag `49.1.0`.
- Licence: Unicode License V3 (`data/cldr-49.1.0/LICENSE`).
- Words that are only in the scenarios come from `spec/features/`.

Each language has a section below. A task writes only in the sections of its languages. It adds each
further source with its licence.

### Catalan

- CLDR: `data/cldr-49.1.0/ca/` (`ca-gregorian.json`: names of months and weekdays).
- Table: `src/language/catalan.rs`.
- Further sources: none. The capital letters, the short forms for output (`%a`, `%b`), the weekday letters (`%v`), the ordinal endings, the day periods and the phrase words come from the scenarios in `spec/features/`. Short forms for Friday and Saturday in Catalan are not in a scenario: they are the first three letters.

### Danish

- CLDR: `data/cldr-49.1.0/da/`.
- Further sources: none.

### Dutch

- CLDR: `data/cldr-49.1.0/nl/`.
- Table: `src/language/dutch.rs`. Words that are only in the scenarios (`spec/features/languages/phrases.feature`, `spec/features/rendering/language-rendering.feature`) come from the scenarios.
- Further sources: none.

### English

- CLDR: `data/cldr-49.1.0/en/`.
- Further sources: none.

### Finnish

- CLDR: `data/cldr-49.1.0/fi/`.
- Table: `src/language/finnish.rs`. Words that are only in the scenarios (`spec/features/languages/phrases.feature`, `spec/features/rendering/language-rendering.feature`) come from the scenarios.
- Further sources: none.

### French

- CLDR: `data/cldr-49.1.0/fr/` (`ca-gregorian.json`: names of months and weekdays).
- Table: `src/language/french.rs`.
- Further sources: none. The capital letters, the short forms for output (`%a`, `%b`), the weekday letters (`%v`), the ordinal endings, the day periods and the phrase words come from the scenarios in `spec/features/`. Short forms for Friday and Saturday in Catalan are not in a scenario: they are the first three letters.

### German

- CLDR: `data/cldr-49.1.0/de/`.
- Table: `src/language/german.rs`. Words that are only in the scenarios (`spec/features/languages/phrases.feature`, `spec/features/rendering/language-rendering.feature`) come from the scenarios.
- Further sources: none.

### Italian

- CLDR: `data/cldr-49.1.0/it/` (`ca-gregorian.json`: names of months and weekdays).
- Table: `src/language/italian.rs`.
- Further sources: none. The capital letters, the short forms for output (`%a`, `%b`), the weekday letters (`%v`), the ordinal endings, the day periods and the phrase words come from the scenarios in `spec/features/`. Short forms for Friday and Saturday in Catalan are not in a scenario: they are the first three letters.

### Norwegian

- CLDR: `data/cldr-49.1.0/no/`.
- Further sources: none.

### Polish

- DL-45: the phrase words (`zeszły`, `następny`, `za`, `temu`, `o`, `północ`, unit words) come from the scenarios of `spec/features/languages/phrases.feature` and from CLDR `dateFields.json`.
- CLDR: `data/cldr-49.1.0/pl/`.
- Further sources: the short weekday forms (`po`, `wt`, `śr`, `cz`, `ni`), the letters (`ś.`), the name `luty` for
  February, the day words (`wczoraj`, `jutro`, `dzisaj`, `południe`) and the day number with a
  period come from the scenarios of `spec/features/languages/phrases.feature`,
  `spec/features/rendering/language-rendering.feature` and
  `spec/features/day-ordinal/localized-day-ordinal.feature`.

### Portuguese

- CLDR: `data/cldr-49.1.0/pt/`.
- Further sources: none. Word table: `src/language/portuguese.rs`. The short weekday names (`segunda`, `terça`, `quarta`, `quinta`, `sexta`), the capital first letter of months, the weekday letters, the phrase words and the accent-free spellings come from the scenarios.

### Romanian

- CLDR: `data/cldr-49.1.0/ro/`.
- Further sources: none. Word table: `src/language/romanian.rs`. The short month `mart`, the weekday letters, the ordinal form `a 5-a`, the phrase words and the `î` and accent-free spellings come from the scenarios.

### Russian

- DL-45: the phrase words (`предыдущий`, `вперед`, `назад`, `позже`, `вечера`, `дня`, unit words) come from the scenarios of `spec/features/languages/phrases.feature` and from CLDR `dateFields.json`.
- CLDR: `data/cldr-49.1.0/ru/`.
- Further sources: the three-letter weekday forms (`пнд`, `вск`), the month forms (`мрт`, `фев`, `сен`), the
  letters, the day words (`вчера`, `сегодня`, `завтра`, `полдень`), the day marks `ДП` and `ПП`,
  the year mark `г.` and the plain day number come from the scenarios of the same feature files.

### Spanish

- CLDR: `data/cldr-49.1.0/es/`.
- Further sources: none. Word table: `src/language/spanish.rs`. The capital first letters, the weekday letters, the phrase words and the accent-free spellings come from the scenarios.

### Swedish

- CLDR: `data/cldr-49.1.0/sv/`.
- Further sources: none.

### Turkish

- DL-45: the phrase words (`gelecek`, `son`, `her`, `saat`, `gece yarısı`, `yarım`, unit words) come from the scenarios of `spec/features/languages/phrases.feature` and from CLDR `dateFields.json`.
- CLDR: `data/cldr-49.1.0/tr/`.
- Further sources: the lower-case names, the weekday letters (`Pt`, `Ç`, `Pr`, `P`), the marks `ögleden önce` and
  `öğleden sonra`, the day words (`dün`, `bugün`, `yarın`, `öğlen`) and the day numbers in words
  (`bir` to `otuz bir`) come from the scenarios of the same feature files.

## Zone data (DL-07)

- Source: the IANA time zone database, release 2026c, in `data/tzdb-2026c/` (public domain).
- `tools/gen_zone_data.py` makes `src/zone/generated/zones.txt` from it. The file records the
  release and the SHA-256 of the source files. `python3 -I tools/gen_zone_data.py --check` compares
  the stored file with a new result. Do not edit the file by hand.
- `tools/gen_zone_fixtures.py` makes `tests/fixtures/zdump_zones.txt` with `zic` and `zdump` from the
  same files. The tests read the stored text.

## DL-09: zone names

* Zone names, links, abbreviations and offsets come from the IANA time zone database 2026c
  (`data/tzdb-2026c/`), through the generated zone data.
* The ISO 8601 designator `Z` for UTC names itself.
* The order of zones for an ambiguous abbreviation or offset is documented in `docs/DIFFERENCES.md`.

## DL-10: ISO date forms

* ISO 8601 calendar, ordinal and week dates, and the truncated forms (reduced precision and
  omitted leading parts). The forms are taken from the scenarios of `parsing/date-text`.

## DL-11: English words, numeric and named dates

* Month and weekday names (full and three-letter forms) come from the Unicode CLDR 49.1.0,
  `data/cldr-49.1.0/en/ca-gregorian.json`, formatting names (Unicode License v3).
* The forms of numeric and named dates are taken from the scenarios of `parsing/date-text` and
  `parsing/date-text-truncated`.

## DL-18: pattern parsing

* The month and weekday names of French, German and Spanish in `WordTable::for_language` come from
  the Unicode CLDR 49.1.0, `data/cldr-49.1.0/{fr,de,es}/ca-gregorian.json`, formatting names, wide
  and abbreviated, without the final period (Unicode License v3).
* The letters for unknown zone words follow the military zone table of RFC 822, section 5.1.
* ISO 8601 week dates for `%G`, `%W` and `%J`.

## DL-26: frequency grammar

* The English phrases of a frequency (`every`, `each`, `first` to `fifth`, `last`, `day`, `of`,
  `in`, and the ordinal endings) come from the scenarios of
  `spec/features/recurrence/frequency-grammar.feature`. Month and weekday names come from the
  English `WordTable`.
* Week numbers follow ISO 8601 week dates with the configured week rules.
* Language selection (DL-40): the English words `overmorrow`, `ereyesterday`, `from now`, the
  short form `Sept` and the day ordinals (`1st`, `2nd`, `3rd`, `4th`, `11th`) come from the
  scenarios of `spec/features/languages/phrases.feature` and
  `spec/features/day-ordinal/localized-day-ordinal.feature`. The aliases `en`, `en_us` and
  `en-us` come from `spec/features/languages/selectors.feature`.

## Danish (DL-41)

* Month and weekday names come from the Unicode CLDR 49.1.0, `data/cldr-49.1.0/da/ca-gregorian.json`,
  formatting names, wide, abbreviated and short (Unicode License v3). Table: `src/language/danish.rs`.
* The capital letters, the three-letter forms, the day phrases (`igår`, `imorgen`, `idag`), the
  phrase words, `FM`/`EM` and the ordinal `N.` come from the scenarios of
  `spec/features/languages/phrases.feature`, `parsing/languages.feature`,
  `rendering/language-rendering.feature` and `day-ordinal/localized-day-ordinal.feature`.

## Norwegian (DL-41)

* Month and weekday names come from the Unicode CLDR 49.1.0, `data/cldr-49.1.0/no/ca-gregorian.json`,
  formatting names, wide, abbreviated and short (Unicode License v3). Table: `src/language/norwegian.rs`.
* The lowercase forms, the three-letter forms, the phrase words, `FM`/`EM` and the ordinal words
  (`første` to `trettiførste`) come from the same scenarios as for Danish.

## Swedish (DL-41)

* Month and weekday names come from the Unicode CLDR 49.1.0, `data/cldr-49.1.0/sv/ca-gregorian.json`,
  formatting names, wide, abbreviated and short (Unicode License v3). Table: `src/language/swedish.rs`.
* The capital letters, the three-letter forms, the phrase words, `kl`, `FM`/`EM` and the ordinal
  `N:a` / `N:e` come from the same scenarios as for Danish.
