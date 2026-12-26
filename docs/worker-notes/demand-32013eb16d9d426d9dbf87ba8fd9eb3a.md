Start: read AGENTS.md, run tools/spec_enabled.sh DL-53, fix diffs in src/, add tools/spec-enabled/DL-53.txt.
Found 132 fail (DA47 NO42 SV43). Plan: convert danish/norwegian/swedish tables to new WordTable style like dutch.rs/german.rs (phrases, words, date_words, hour_word, day_suffixes), fix in src/language.rs.
- 2026-12-26T08:25:42Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-32013eb16d9d426d9dbf87ba8fd9eb3a.md.
Approach: keep Spec+LEXICON for da/no/sv, extend lexicon + to_english (skip empty). Probe: python3 /tmp/pr/probe.py Lang read|duration|repeat text..
Spec DL-53 541 pass after lexicon edits. Next: DL-53.txt, rust tests tests/language_nordic_native.rs, docs, changelog, gate.
