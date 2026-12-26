# Encoding

Methods of `src/encoding.rs`. Gap: no published source for the choice of the encodings; the character tables come from public mapping files and the order of the candidates is from the scenarios.

## is_known

Calculates: Tells whether an encoding name is supported. The name is made lower case, trimmed and mapped to its canonical form (for example `utf8` to `utf-8`); it is known when it is one of the built-in encodings or has a table.

## decode

Calculates: Decodes bytes under a named encoding. UTF-8 and ASCII are checked as they are (UTF-8 with a byte order mark is refused); UTF-16 and UTF-32 use the byte order mark or the named byte order; other encodings map each byte of 0x80 and above through a table, and an unassigned entry refuses the whole input. An unknown name or invalid bytes give none.

## auto_candidates

Calculates: Gives the encodings that are tried after UTF-8, in order, for a language name or code. Western European languages try ISO-8859-1, ISO-8859-15 and CP1252; other languages have their own list; an unknown language gives none.
