Start: run tools/spec_enabled.sh DL-48, fix failures.
Diagnosed 25 failures: panic at parse_text.rs:680 (char boundary), bare weekday direction, nth weekday forms, week forms, DOW refusals. Fixing in parse_text.rs/parse.rs.
- 2026-12-26T00:19:09Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-099c4b8dcddb4064bb5cf8e0801aea12.md, src/parse.rs, src/parse_text.rs, tests/iso_dates.rs, tools/spec-enabled/DL-48.txt.
