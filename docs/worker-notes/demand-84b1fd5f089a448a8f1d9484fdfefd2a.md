Plan: build, run tools/spec_enabled.sh DL-39, fix diffs, README/CHANGELOG, add DL-39.txt
- 2026-12-25T11:57:21Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/DIFFERENCES.md, docs/SOURCES.md, docs/worker-notes/demand-84b1fd5f089a448a8f1d9484fdfefd2a.md, src/bin/adapter/arithmetic.rs, src/bin/adapter/languages.rs, src/format.rs, src/language.rs, src/language/dutch.rs, src/language/finnish.rs, src/language/german.rs, src/parse_text.rs, tests/language_nl_de_fi.rs.
Added script.run framework in src/bin/adapter/scripted_cases.rs (14/178 pass); next: value, format, root/functions ops. DL-39.txt not added until 178 pass.
split/join delegated; 39/178
Stopped at 44/178 (year-periods added). Remaining: add/difference/sum/assign, recurrence occurrences, events, one-call functions, zone-lookup/convert/period-at, settings, parse-time/format/replace. DL-39.txt NOT added (gate would fail).
