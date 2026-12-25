Start DL-13: run spec_enabled, see failures, implement offsets in parse_text.
Plan: new src/offset_text.rs, adapter handler offset.parse, enable file. Label rule: first candidate zone matching at instant, abbr kept only if roundtrips.
Done: 42 scenarios pass, gate green, tests/offset_text.rs added.
