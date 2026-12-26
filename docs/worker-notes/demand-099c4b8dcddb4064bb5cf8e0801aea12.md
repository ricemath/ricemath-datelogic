Start: run tools/spec_enabled.sh DL-48, fix failures.
Diagnosed 25 failures: panic at parse_text.rs:680 (char boundary), bare weekday direction, nth weekday forms, week forms, DOW refusals. Fixing in parse_text.rs/parse.rs.
- 2026-12-26T00:19:09Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-099c4b8dcddb4064bb5cf8e0801aea12.md, src/parse.rs, src/parse_text.rs, tests/iso_dates.rs, tools/spec-enabled/DL-48.txt.
All 25 fixed: DL-48 722/722. Added spec-enabled/DL-48.txt, tests in tests/iso_dates.rs, CHANGELOG. Full gate running; fixed parse.rs unit test expectation for '40 Feb29' (InvalidDate).
- 2026-12-26T00:21:10Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-099c4b8dcddb4064bb5cf8e0801aea12.md, src/parse.rs, src/parse_text.rs, tests/iso_dates.rs, tools/spec-enabled/DL-48.txt.
- 2026-12-26T00:22:10Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-099c4b8dcddb4064bb5cf8e0801aea12.md, src/parse.rs, src/parse_text.rs, tests/iso_dates.rs, tools/spec-enabled/DL-48.txt.
