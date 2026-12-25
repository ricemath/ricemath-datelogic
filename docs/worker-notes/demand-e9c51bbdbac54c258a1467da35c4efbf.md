Plan: add Danish/Norwegian/Swedish tables following English (DL-40) pattern; run spec_enabled DL-41.
- 2026-12-25T11:35:05Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e9c51bbdbac54c258a1467da35c4efbf.md.
Plan detail: translation layer in language.rs (local phrase -> English tokens) used by parse_instant/duration/frequency; per-language files src/language/{danish,norwegian,swedish}.rs
- 2026-12-25T11:37:06Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-e9c51bbdbac54c258a1467da35c4efbf.md.
turn ~24: language.rs has Spec/OrdinalStyle/Extra fields; next: language/{danish,norwegian,swedish}.rs, to_english, format.rs %v %p %E, parse_instant+adapter hooks
implemented; spec_enabled DL-41 156 pass; running gate
- 2026-12-25T11:41:08Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/DIFFERENCES.md, docs/SOURCES.md, docs/worker-notes/demand-e9c51bbdbac54c258a1467da35c4efbf.md, src/bin/adapter/languages.rs, src/format.rs, src/language.rs, src/language/danish.rs, src/language/norwegian.rs, src/language/swedish.rs, src/parse_text.rs, tests/language_nordic.rs, tools/spec-enabled/DL-41.txt.
