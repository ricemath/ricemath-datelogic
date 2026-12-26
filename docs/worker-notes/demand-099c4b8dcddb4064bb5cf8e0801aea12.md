Start: run tools/spec_enabled.sh DL-48, fix failures.
Diagnosed 25 failures: panic at parse_text.rs:680 (char boundary), bare weekday direction, nth weekday forms, week forms, DOW refusals. Fixing in parse_text.rs/parse.rs.
