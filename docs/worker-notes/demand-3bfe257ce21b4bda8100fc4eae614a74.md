Plan: port src/interval.rs to go/interval.go (value module is already in Go: Instant in datelogic.go).
Go name clash: Kind is the error kind, so interval types are IntervalKind/IntervalMode/IntervalCalc.
Then: interval_test.go, remove interval and value from openModules, update README, replay entries if scenarios exist.
- 2026-12-26T10:49:38Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/DIFFERENCES.md, docs/bibliography/functions.toml, docs/language-surface.md, docs/methods/arithmetic.md, docs/methods/business_arith.md, docs/methods/events.md, docs/pages/bibliography.md, docs/worker-notes/demand-3bfe257ce21b4bda8100fc4eae614a74.md, spec/steps/edge_cz_common.py, src/arithmetic.rs.
interval.go written; next test file, coverage, README
done: interval.go, interval_test.go, README, coverage; gofmt/vet/test run
