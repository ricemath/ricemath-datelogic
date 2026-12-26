Start: read AGENTS.md, run tools/spec_enabled.sh DL-49, fix failures in src/.
- 2026-12-26T00:54:07Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md.
- 2026-12-26T00:55:08Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md.
Found 59 failing: ABBR, EPOCH, OFFSET, RELBUS, RELDST. Fixing in src/.
- 2026-12-26T00:56:39Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, tools/q.py.
Real failures: 169 (tail -60 hid them). Main cause so far: value for explicit zone should be civil time of text, universal=UTC; investigating edge_session.rs shown_value
Committed zone-shown fix (169->118 fails). Next: rewrite duration() in parse_text.rs (units, signs, ago/later, DST, business), then epoch/zone tokens/clock
relative_span.rs done (66 left: previous/following, 9:15am tomorrow, epoch, zones tokens, clock, half, named, reldow)
epoch + previous/following done; remaining: zones tokens, clock, half, named, reldow, 9:15am tomorrow
CLOCK/HALF/NAMED done via read_clock_only. 34 left: RELDOW(14), 9:15am tomorrow, ABBR/OFF zone tokens
- 2026-12-26T01:05:33Z launcher: no commit for 61 s; 776 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
- 2026-12-26T01:06:46Z launcher: no commit for 68 s; 849 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
- 2026-12-26T01:07:46Z launcher: no commit for 60 s; 909 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
- 2026-12-26T01:08:51Z launcher: no commit for 64 s; 974 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
- 2026-12-26T01:09:56Z launcher: no commit for 64 s; 1038 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
- 2026-12-26T01:10:58Z launcher: no commit for 62 s; 1101 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
- 2026-12-26T01:12:05Z launcher: no commit for 65 s; 1167 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
RELDOW done, no regressions. left: 9:15am tomorrow, ABBR(11), OFF(8)
- 2026-12-26T01:14:16Z launcher: no commit for 60 s; 1298 s elapsed. Files changed so far: docs/worker-notes/demand-aac3a1065bf4487f91e6012dfbddeaeb.md, src/lib.rs, src/parse_text.rs, src/relative_span.rs, src/text_session.rs, tools/clock_only.rs.txt, tools/q.py.
zone token patch applied; testing
