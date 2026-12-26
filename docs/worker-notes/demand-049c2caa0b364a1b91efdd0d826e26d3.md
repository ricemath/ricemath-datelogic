Plan: port WordTable month_of/weekday_of/ordinal, supplied date/time_text_flags into Go (language.go, supplied.go); to_english needs 16 lexicons -> README reason; remove language, supplied, offset_text from openModules.
Done: language.go, supplied.go, tests, README reasons, openModules trimmed; gofmt/vet/race pass. No scenario calls these functions directly, so replay count is 0.
