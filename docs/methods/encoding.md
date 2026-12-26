# Methods: encoding

Source: `src/encoding.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## is_known

Calculates: whether the encoding name can be decoded. Steps: `canonical(name)` trims the name, lower-cases it and maps the alternative names (`utf8`, `us-ascii`, `latin1`, `windows-125x`, `shift_jis`, `shift-jis`, `sjis`) to one name; the answer is true for `utf-8`, `ascii`, `utf-16`, `utf-16le`, `utf-16be`, `utf-32`, `shiftjis`, or a name in the single-byte tables `TABLES`. No error.

## decode

Calculates: the text of bytes under a named encoding. Steps: canonical name; `utf-8`: the bytes must be valid UTF-8 and must not start with U+FEFF; `ascii` and `shiftjis`: only bytes below 128 are accepted, each is one character; `utf-16`: needs a byte order mark FF FE (little endian) or FE FF (big endian) and decodes the rest; the other names decode through their tables. Result `None` for an unknown name or bytes that are not valid.

## auto_candidates

Calculates: the list of encodings that a language tries after UTF-8. Steps: trim and lower-case the language name or code; Catalan, Danish, Dutch, Finnish, French, German, Italian, Norwegian, Portuguese, Spanish and Swedish (name or code) give `iso-8859-1`, `iso-8859-15`, `cp1252`; Polish and Romanian give `iso-8859-2`; Russian gives `koi8-r`, `cp1251`, `iso-8859-5`; Turkish gives `iso-8859-9`; any other language gives an empty list. The lists are a choice of this library; no source is claimed.
