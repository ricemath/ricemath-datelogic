# worker notes demand-37dbfb6b9aae47f3aa65daf2690e0692
- Plan: rewrite .github/workflows/release-ci.yml (native/musl/emulated jobs, pinned actions), add tests/ci_workflows.rs, check tests/ for Command/system-file use (SKIP pattern).
- Found: release-ci.yml calls ricemath/ uses; tests have no Command::new (only src/zone/context.rs, not in scope); no /usr/share in tests.
- 2026-12-25T13:32:51Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/release-ci.yml, docs/worker-notes/demand-37dbfb6b9aae47f3aa65daf2690e0692.md, tests/ci_workflows.rs.
- 2026-12-25T13:33:52Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/release-ci.yml, docs/worker-notes/demand-37dbfb6b9aae47f3aa65daf2690e0692.md, tests/ci_workflows.rs.
- 2026-12-25T13:34:53Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/release-ci.yml, docs/worker-notes/demand-37dbfb6b9aae47f3aa65daf2690e0692.md, tests/ci_workflows.rs.
- Done: workflow rewritten, tests/ci_workflows.rs 3 tests pass, gate GREEN. src/zone/context.rs runs sh (out of scope, not changed).
