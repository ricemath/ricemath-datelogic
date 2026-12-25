DL-29: read AGENTS, run scenarios (17/147 pass). Plan: read recurrence modifiers protocol + recurrence.rs, implement modifiers, add spec-enabled file.
- 2026-12-25T09:40:49Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-8ffa434ab8cf4c77bb9db7a8d14aa240.md.
Semantics derived from scenarios: PD/PT/ND/NT weekday moves, WD weekday of current week, FD/BD days, FW/BW working days (FW from non-working starts at next working day), CWD/CWN/CWP nearest working day excluding self (tie: setting/next/prev), NWD/PWD/DWD, IBD/NBD/IWn/NWn filters, EASTER. Env gets tomorrow_first + holidays(Rc<Calendar>). Modifiers become transforms; every successful modifier set clears anchor.
modifier core written (recurrence.rs); next: wire nth/step/dates/set_modifiers, adapter holidays, run scenarios
scenarios 146/147 then easter fix; next: rust tests in recurrence.rs, gate
- 2026-12-25T09:47:24Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: docs/worker-notes/demand-8ffa434ab8cf4c77bb9db7a8d14aa240.md, src/bin/adapter/recurrence.rs, src/bin/adapter/zones_business.rs, src/business.rs, src/recurrence.rs, tools/spec-enabled/DL-29.txt.
