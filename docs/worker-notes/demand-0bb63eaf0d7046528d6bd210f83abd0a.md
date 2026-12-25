Start: read AGENTS.md, check state of DL-15 (spec_enabled), continue from merged head.
Found: full parse rejects '2040-02-29 16' and 'Feb 2040' (unrecognized); 10 spec failures total; investigating src/parse_text.rs
Added Mon YYYY (parse.rs) and 'ISODATE H' (parse_text.rs); next: parse-cache + input-history failures in adapter
