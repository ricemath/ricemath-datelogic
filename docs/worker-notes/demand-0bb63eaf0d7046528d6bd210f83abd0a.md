Start: read AGENTS.md, check state of DL-15 (spec_enabled), continue from merged head.
Found: full parse rejects '2040-02-29 16' and 'Feb 2040' (unrecognized); 10 spec failures total; investigating src/parse_text.rs
Added Mon YYYY (parse.rs) and 'ISODATE H' (parse_text.rs); next: parse-cache + input-history failures in adapter
- 2026-12-25T02:18:14Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/DIFFERENCES.md, docs/worker-notes/demand-0bb63eaf0d7046528d6bd210f83abd0a.md, src/arithmetic.rs, src/bin/adapter/arithmetic.rs, src/interval.rs, src/lib.rs, src/parse.rs, src/parse_text.rs, src/supplied.rs, tools/spec-enabled/DL-19.txt, tools/spec_enabled.sh.
