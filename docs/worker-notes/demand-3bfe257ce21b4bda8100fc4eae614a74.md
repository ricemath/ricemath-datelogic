Plan: port src/interval.rs to go/interval.go (value module is already in Go: Instant in datelogic.go).
Go name clash: Kind is the error kind, so interval types are IntervalKind/IntervalMode/IntervalCalc.
Then: interval_test.go, remove interval and value from openModules, update README, replay entries if scenarios exist.
