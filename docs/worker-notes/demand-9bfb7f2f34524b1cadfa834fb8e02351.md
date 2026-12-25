DL-33 plan: add business-hour getters to Context, add next/previous/nearest/working-moment to business::Calendar, wire adapter zones_business.rs (interface value/text, check_time, next/previous/nearest), add tests + tools/spec-enabled/DL-33.txt.
Model from scenarios: next/previous = adjust forward to working moment, then step n working days; nearest = closest working day, tie by later flag.
- 2026-12-25T09:23:43Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-9bfb7f2f34524b1cadfa834fb8e02351.md, src/bin/adapter/zones_business.rs, src/business.rs, src/settings.rs, tools/spec-enabled/DL-33.txt.
- 2026-12-25T09:24:43Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-9bfb7f2f34524b1cadfa834fb8e02351.md, src/bin/adapter/zones_business.rs, src/business.rs, src/settings.rs, tools/spec-enabled/DL-33.txt.
- 2026-12-25T09:25:44Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-9bfb7f2f34524b1cadfa834fb8e02351.md, src/bin/adapter/zones_business.rs, src/business.rs, src/settings.rs, tools/spec-enabled/DL-33.txt.
DL-33: implemented, 17 scenarios pass; running gate
