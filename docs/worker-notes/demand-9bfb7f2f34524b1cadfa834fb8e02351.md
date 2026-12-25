DL-33 plan: add business-hour getters to Context, add next/previous/nearest/working-moment to business::Calendar, wire adapter zones_business.rs (interface value/text, check_time, next/previous/nearest), add tests + tools/spec-enabled/DL-33.txt.
Model from scenarios: next/previous = adjust forward to working moment, then step n working days; nearest = closest working day, tie by later flag.
